"""Exercise native CI scheduling with real Git trees."""

from pathlib import Path
from subprocess import check_output
from tempfile import TemporaryDirectory
import unittest


SCRIPT = Path(__file__).resolve().with_name("native_ci_required.sh")


class NativeScope(unittest.TestCase):
    def setUp(self):
        temporary = TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.git("init", "-q")
        self.git("config", "user.name", "CI Test")
        self.git("config", "user.email", "ci@example.invalid")
        self.write("native/addon/src/lib.rs")
        self.commit()
        self.base = self.git("rev-parse", "HEAD")

    def git(self, *args):
        return check_output(["git", *args], cwd=self.root, text=True).strip()

    def write(self, name):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("test\n")

    def commit(self):
        self.git("add", "-A")
        self.git("-c", "commit.gpgsign=false", "commit", "-qm", "fixture")

    def requires_native(self, base):
        return check_output(["sh", str(SCRIPT), base], cwd=self.root, text=True).strip()

    def test_tool_catalog_and_docs(self):
        for path in ("src/server.rs", "src/main.rs", "docs/guide.md", "README.ko.md",
                     "scripts/measure_tool_profiles.py", "tests/js/fixture.test.mjs"):
            self.write(path)
        self.commit()
        self.assertEqual(self.requires_native(self.base), "false")
        for base in ("", "0" * 40, self.git("rev-parse", "HEAD")):
            self.assertEqual(self.requires_native(base), "true")

    def test_platform_code_in_the_server_still_requests_a_mac(self):
        self.write("src/server.rs")
        server = self.root / "src/server.rs"
        server.write_text('#[cfg(target_os = "macos")]\nfn platform_status() {}\n')
        self.commit()
        self.assertEqual(self.requires_native(self.base), "true")
        before = self.git("rev-parse", "HEAD")
        server.write_text("fn platform_status() {}\n")
        self.commit()
        self.assertEqual(self.requires_native(before), "true")

    def test_pr_merge_uses_first_parent_for_the_full_change(self):
        self.git("checkout", "-qb", "topic")
        self.write("src/server.rs")
        self.commit()
        proposal = self.git("rev-parse", "HEAD")
        self.git("checkout", "-q", "--detach", self.base)
        self.assertEqual(check_output(
            ["sh", str(SCRIPT), self.base, proposal], cwd=self.root, text=True,
        ).strip(), "false")
        self.git("-c", "commit.gpgsign=false", "merge", "--no-ff", "-qm", "PR", "topic")
        self.assertEqual(self.requires_native(self.base), "false")

    def test_native_deletion_survives_a_rename_into_docs(self):
        target = self.root / "docs/moved.md"
        target.parent.mkdir()
        (self.root / "native/addon/src/lib.rs").rename(target)
        self.commit()
        self.assertEqual(self.requires_native(self.base), "true")

    def test_sensitive_and_unclassified_paths_require_a_mac(self):
        for name in ("src/hardware.rs", "src/native_install.rs", "Cargo.lock",
                     "native/build.sh", ".github/workflows/ci.yml", "unknown\nfile"):
            with self.subTest(path=name):
                base = self.git("rev-parse", "HEAD")
                self.write(name)
                self.write("docs/" + name + ".md")
                self.commit()
                self.assertEqual(self.requires_native(base), "true")
