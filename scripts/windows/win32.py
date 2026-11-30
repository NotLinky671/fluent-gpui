"""Win32 window and DPI helpers shared by the Native Shell probes."""

import ctypes
import ctypes.wintypes as wintypes

user32 = ctypes.WinDLL("user32", use_last_error=True)


def enable_dpi_awareness() -> None:
    try:
        user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
    except AttributeError:
        user32.SetProcessDPIAware()


def find_window(pid: int) -> int:
    """The probe's own window: the largest visible one that is not an IME helper."""
    found: list[tuple[int, int]] = []
    proc = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

    def visit(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value != pid or not user32.IsWindowVisible(hwnd):
            return True
        name = ctypes.create_unicode_buffer(64)
        user32.GetClassNameW(hwnd, name, 64)
        if name.value in ("IME", "MSCTFIME UI", "Default IME"):
            return True
        width, height = client_size(hwnd)
        if width >= 200 and height >= 200:
            found.append((width * height, hwnd))
        return True

    user32.EnumWindows(proc(visit), 0)
    if not found:
        raise RuntimeError(f"no visible window for pid {pid}")
    return max(found)[1]


def client_origin(hwnd: int) -> tuple[int, int]:
    """Where the client area starts on screen, in physical pixels."""
    rect = wintypes.RECT()
    user32.GetClientRect(hwnd, ctypes.byref(rect))
    origin = wintypes.POINT(0, 0)
    user32.ClientToScreen(hwnd, ctypes.byref(origin))
    return origin.x, origin.y


def client_size(hwnd: int) -> tuple[int, int]:
    rect = wintypes.RECT()
    user32.GetClientRect(hwnd, ctypes.byref(rect))
    return rect.right - rect.left, rect.bottom - rect.top


def scale_of(hwnd: int) -> float:
    try:
        return user32.GetDpiForWindow(hwnd) / 96.0
    except AttributeError:
        return 1.0
