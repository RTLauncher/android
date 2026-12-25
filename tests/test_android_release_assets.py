"""A release needs every ABI; partial matrix output must not be published."""
import importlib.util
from pathlib import Path
import sys
import tempfile
import unittest
import zipfile

ANDROID = Path(__file__).resolve().parents[1] / "packaging/android"
sys.path.insert(0, str(ANDROID))
spec = importlib.util.spec_from_file_location("android_release_assets", ANDROID / "release_assets.py")
release = importlib.util.module_from_spec(spec)
spec.loader.exec_module(release)
sys.path.pop(0)


class ReleaseAssets(unittest.TestCase):
    def test_partial_matrix_fails_before_shared_assets_and_complete_matrix_preserves_apks(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            visuals = root / "visuals"
            visuals.mkdir()
            (visuals / "horizon-shaders.toml").write_bytes(b"original pack metadata")
            with self.assertRaisesRegex(ValueError, "arm64-v8a"):
                release.prepare(root, "v26.3_0.1.0", visuals)
            self.assertFalse((root / "Visuals.zip").exists())
            arm64 = root / "minecraft-26.3_0.1.0.apk"
            arm64.write_bytes(b"arm64 APK")
            release.prepare(root, "v26.3_0.1.0", visuals)
            with zipfile.ZipFile(root / "Visuals.zip") as archive:
                self.assertEqual(archive.read("horizon-shaders.toml"), b"original pack metadata")
            self.assertEqual(arm64.read_bytes(), b"arm64 APK")
