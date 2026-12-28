"""The guard of paths: what it refuses, in the first folder and in a lane's copy."""
import os
import tempfile
import unittest

from guard_paths import refusal


class Guard(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)
        self.root = os.path.join(self.folder.name, "uniti-os")
        self.lane = os.path.join(self.root, ".claude", "worktrees", "login")
        os.makedirs(self.lane)

    def asked(self, path, cwd=None, root=None):
        return refusal(path, cwd or self.root, root or self.root)

    def test_the_repositorys_own_files_are_free(self):
        for path in ("README.md", "components/c1-kernel/component.toml", ".claude/settings.json"):
            self.assertIsNone(self.asked(os.path.join(self.root, path)))
        self.assertIsNone(self.asked(os.path.join(self.folder.name, "CLAUDE.md")))

    def test_submodules_and_other_repositories_are_refused(self):
        for path in ("specification/spec/a.md", "standard/README.md", "../system-design/log.md"):
            self.assertIsNotNone(self.asked(os.path.join(self.root, path)), path)

    @unittest.skipUnless(os.name == "nt", "Windows writes a path in several ways")
    def test_a_path_written_otherwise_is_the_same(self):
        path = os.path.join(self.root, "standard", "README.md")
        drive, rest = os.path.splitdrive(path)
        for written in ("\\\\?\\" + path, "/" + drive[0].lower() + rest.replace("\\", "/")):
            self.assertIsNotNone(self.asked(written), written)

    def test_a_lanes_copy_is_guarded_as_the_first(self):
        for root in (self.root, self.lane):
            for cwd in (self.root, self.lane):
                self.assertIsNone(self.asked(os.path.join(self.lane, "README.md"), cwd, root))
                self.assertIsNotNone(self.asked(os.path.join(self.lane, "standard", "a"), cwd, root))
                self.assertIsNotNone(
                    self.asked(os.path.join(self.folder.name, "uniti-standard", "a"), cwd, root))

    def test_a_lane_changes_its_own_copy_alone(self):
        for root in (self.root, self.lane):
            for path in ("README.md", os.path.join(".claude", "worktrees", "runner", "README.md")):
                self.assertIsNotNone(self.asked(os.path.join(self.root, path), self.lane, root))


if __name__ == "__main__":
    unittest.main()
