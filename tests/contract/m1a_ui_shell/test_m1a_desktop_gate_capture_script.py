import importlib.util
import math
import sys
from pathlib import Path


REPO_ROOT = Path(__file__).resolve().parents[3]
SCRIPT_PATH = REPO_ROOT / "scripts" / "m1a_desktop_gate_capture.py"


def load_capture_module():
    spec = importlib.util.spec_from_file_location("m1a_desktop_gate_capture", SCRIPT_PATH)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


def test_select_linux_capture_command_prefers_available_tool():
    module = load_capture_module()

    command = module.select_linux_capture_command(lambda name: name == "gnome-screenshot", Path("capture.png"))

    assert command == ["gnome-screenshot", "-f", "capture.png"]


def test_select_linux_capture_command_uses_import_window_root():
    module = load_capture_module()

    command = module.select_linux_capture_command(lambda name: name == "import", Path("capture.png"))

    assert command == ["import", "-window", "root", "capture.png"]


def test_auto_capture_requires_supported_platform():
    module = load_capture_module()

    result = module.capture_screen("unsupported", Path("capture.png"))

    assert result["passed"] is False
    assert "unsupported platform" in result["error"]


def test_capture_extension_accepts_png():
    module = load_capture_module()

    assert module.capture_suffix_for_platform("linux") == ".png"
    assert module.capture_suffix_for_platform("windows") == ".png"


def test_windows_capture_command_escapes_single_quote_path():
    module = load_capture_module()

    command = module.windows_capture_command(Path("build/evidence/o'hare/capture.png"))
    script = command[-1]

    assert "o''hare" in script
    assert "o'hare" not in script


def test_resolve_evidence_root_rejects_paths_outside_repo():
    module = load_capture_module()

    try:
        module.resolve_evidence_root(Path("../outside"), "linux")
    except SystemExit as exc:
        assert "evidence root must stay under repo" in str(exc)
    else:
        raise AssertionError("expected SystemExit for path outside repo")


def test_pytest_command_uses_current_python_executable():
    module = load_capture_module()

    command = module.pytest_contract_command()

    assert command[0] == sys.executable
    assert command[1:3] == ["-m", "pytest"]
    assert "tests/contract/m1a_ui_shell/test_m1a_ui_shell_static.py" in command


def test_capture_delay_defaults_and_accepts_non_negative_values():
    module = load_capture_module()

    assert module.validate_capture_delay(0.0) == 0.0
    assert module.validate_capture_delay(1.25) == 1.25
    for invalid in (-0.1, math.nan, math.inf, -math.inf):
        try:
            module.validate_capture_delay(invalid)
        except SystemExit as exc:
            assert "capture delay must be a finite non-negative number" in str(exc)
        else:
            raise AssertionError(f"expected SystemExit for invalid capture delay: {invalid}")
