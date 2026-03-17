from src.utils import is_whitelisted


def test_whitelist_by_name_and_path():
    cfg = {
        "filters": {
            "whitelist_process_names": ["explorer.exe"],
            "whitelist_paths": ["C:\\Windows\\System32\\"],
        }
    }

    assert is_whitelisted("explorer.exe", "C:\\x\\y.exe", cfg)
    assert is_whitelisted("foo.exe", "C:\\Windows\\System32\\foo.exe", cfg)
    assert not is_whitelisted("foo.exe", "D:\\Apps\\foo.exe", cfg)
