param([Parameter(Mandatory)][long]$WindowHandle)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
$root = [Windows.Automation.AutomationElement]::FromHandle([IntPtr]$WindowHandle)
$condition = [Windows.Automation.Condition]::TrueCondition
$events = $null

function Start-Events {
    $assemblies = @([Windows.Automation.Automation].Assembly.Location,
                    [Windows.Automation.AutomationElementIdentifiers].Assembly.Location)
    Add-Type -ReferencedAssemblies $assemblies -TypeDefinition @'
using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Windows.Automation;

public sealed class GalleryEvents : IDisposable
{
    readonly ConcurrentQueue<string> events = new ConcurrentQueue<string>();
    readonly AutomationElement root;
    readonly AutomationPropertyChangedEventHandler name;

    public GalleryEvents(AutomationElement root)
    {
        this.root = root;
        name = OnName;

        Automation.AddAutomationPropertyChangedEventHandler(
            root, TreeScope.Descendants, name, AutomationElement.NameProperty);
    }

    void OnName(object sender, AutomationPropertyChangedEventArgs args)
    {
        var name = args.NewValue as string;
        if (name != null && name.StartsWith("Carousel, slide ", StringComparison.Ordinal))
            events.Enqueue(name);
    }

    public string[] Drain()
    {
        var batch = new List<string>();
        string item;
        while (events.TryDequeue(out item))
            batch.Add(item);
        return batch.ToArray();
    }

    public void Dispose()
    {
        Automation.RemoveAutomationPropertyChangedEventHandler(root, name);
    }
}
'@
    return [GalleryEvents]::new($root)
}

function Read-Element($element) {
    $current = $element.Current
    $value = $null
    $protected = $null
    $readonly = $null
    $help = $null
    $valuePattern = $null
    $expanded = $null
    $expansion = $null
    if ($element.TryGetCurrentPattern([Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$expansion)) {
        $expanded = $expansion.Current.ExpandCollapseState.ToString()
    }
    if ($current.ControlType -eq [Windows.Automation.ControlType]::Edit -or
        $current.ControlType -eq [Windows.Automation.ControlType]::ComboBox) {
        if ($current.IsPassword) {
            # Keep actual password values out of both JSON and diagnostics.
            $valuePattern = $null
            $textPattern = $null
            $hasValue = $element.TryGetCurrentPattern([Windows.Automation.ValuePattern]::Pattern, [ref]$valuePattern)
            $hasText = $element.TryGetCurrentPattern([Windows.Automation.TextPattern]::Pattern, [ref]$textPattern)
            $protected = @{
                value_pattern = $hasValue
                value_empty = !$hasValue -or [string]::IsNullOrEmpty($valuePattern.Current.Value)
                text_pattern = $hasText
                text_empty = !$hasText -or [string]::IsNullOrEmpty($textPattern.DocumentRange.GetText(-1))
            }
        } elseif ($element.TryGetCurrentPattern([Windows.Automation.ValuePattern]::Pattern, [ref]$valuePattern)) {
            $valueState = $valuePattern.Current
            $value = $valueState.Value
            $readonly = $valueState.IsReadOnly
            $help = $current.HelpText
        }
    }
    $toggle = $null
    $selectionItem = $null
    $toggleState = if ($element.TryGetCurrentPattern([Windows.Automation.TogglePattern]::Pattern, [ref]$toggle)) {
        $toggle.Current.ToggleState.ToString()
    }
    $selected = if ($element.TryGetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern, [ref]$selectionItem)) {
        $selectionItem.Current.IsSelected
    }
    $rect = $current.BoundingRectangle
    return @{
        enabled = $current.IsEnabled
        toggle = $toggleState
        expanded = $expanded
        selected = $selected
        bounds = @($rect.X, $rect.Y, $rect.Width, $rect.Height)
        value = $value
        readonly = $readonly
        help = $help
        name = $current.Name
        role = $current.ControlType.ProgrammaticName
        focused = $current.HasKeyboardFocus
        focusable = $current.IsKeyboardFocusable
        password = $current.IsPassword
        protected = $protected
        dialog = $element.GetCurrentPropertyValue([Windows.Automation.AutomationElementIdentifiers]::IsDialogProperty, $true)
    }
}

while ($request = [Console]::ReadLine()) {
    try {
        switch ($request) {
            'watch' {
                $events = Start-Events
                $result = $true
            }
            'events' { $result = @($events.Drain()) }
            'tree' {
                $result = @($root.FindAll('Descendants', $condition) | ForEach-Object { Read-Element $_ })
            }
            { $_ -match '^(focus|invoke|expand|collapse) ' } {
                $operation, $name = $request.Split(' ', 2)
                $match = [Windows.Automation.PropertyCondition]::new(
                    [Windows.Automation.AutomationElement]::NameProperty, $name)
                $element = $root.FindFirst('Descendants', $match)
                if ($null -eq $element) { throw "No accessible element named '$name'" }
                switch ($operation) {
                    'focus' { $element.SetFocus() }
                    'invoke' { $element.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke() }
                    'expand' { $element.GetCurrentPattern([Windows.Automation.ExpandCollapsePattern]::Pattern).Expand() }
                    'collapse' { $element.GetCurrentPattern([Windows.Automation.ExpandCollapsePattern]::Pattern).Collapse() }
                }
                $result = $true
            }
            default { throw "Unknown command: $request" }
        }
        ConvertTo-Json -InputObject @{ result = $result } -Compress -Depth 4
    } catch {
        ConvertTo-Json -InputObject @{ error = $_.Exception.Message } -Compress
    }
}
if ($null -ne $events) { $events.Dispose() }
