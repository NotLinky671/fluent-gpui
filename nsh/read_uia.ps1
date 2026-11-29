param([Parameter(Mandatory)][long]$WindowHandle)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
$root = [Windows.Automation.AutomationElement]::FromHandle([IntPtr]$WindowHandle)
$condition = [Windows.Automation.Condition]::TrueCondition

function Read-Element($element) {
    $current = $element.Current
    $value = $null
    if ($current.ControlType -eq [Windows.Automation.ControlType]::Edit -and -not $current.IsPassword) {
        $value = $element.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern).Current.Value
    }
    return @{
        value = $value
        name = $current.Name
        role = $current.ControlType.ProgrammaticName
        focused = $current.HasKeyboardFocus
        focusable = $current.IsKeyboardFocusable
        password = $current.IsPassword
        dialog = $element.GetCurrentPropertyValue([Windows.Automation.AutomationElementIdentifiers]::IsDialogProperty, $true)
    }
}

while ($request = [Console]::ReadLine()) {
    try {
        switch ($request) {
            'tree' {
                $result = @($root.FindAll('Descendants', $condition) | ForEach-Object { Read-Element $_ })
            }
            { $_ -like 'focus *' -or $_ -like 'invoke *' } {
                $operation, $name = $request.Split(' ', 2)
                $match = [Windows.Automation.PropertyCondition]::new(
                    [Windows.Automation.AutomationElement]::NameProperty, $name)
                $element = $root.FindFirst('Descendants', $match)
                if ($null -eq $element) { throw "No accessible element named '$name'" }
                if ($operation -eq 'focus') {
                    $element.SetFocus()
                } else {
                    $element.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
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
