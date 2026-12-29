"""Build the edition of the Commons Ontology Library in the style of the OMG.

GraphArch builds the project of the folder that it gets. The folder of this repository is the project of the website, so
this script puts the ontologies, the figures and the settings of the edition together in a folder of its own.
"""

import argparse
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

VERSION_DATE = re.compile(r"\d{8}")
# GraphArch wants a commit to refer to. This one exists only while the script runs, and does not depend on who runs it.
COMMIT = {
    "GIT_AUTHOR_NAME": "EKGF",
    "GIT_AUTHOR_EMAIL": "noreply@ekgf.org",
    "GIT_AUTHOR_DATE": "2026-03-24T00:00:00Z",
    "GIT_COMMITTER_NAME": "EKGF",
    "GIT_COMMITTER_EMAIL": "noreply@ekgf.org",
    "GIT_COMMITTER_DATE": "2026-03-24T00:00:00Z",
    "GIT_CONFIG_GLOBAL": os.devnull,
    "GIT_CONFIG_SYSTEM": os.devnull,
}


def assemble(root: Path, project: Path) -> None:
    """Put everything that the edition is made of in the empty folder `project`."""
    folders = sorted(path for path in root.iterdir() if path.is_dir() and VERSION_DATE.fullmatch(path.name))
    if not folders:
        raise SystemExit(f"{root} has no folders with ontologies")
    for folder in folders:
        shutil.copytree(folder, project / folder.name)
    shutil.copytree(root / "edition/figures", project / "figures")
    (project / ".grapharch").mkdir()
    shutil.copyfile(root / "edition/project.ttl", project / ".grapharch/grapharch.ttl")
    # The bytes of the ontologies stay as they are, whatever Git's settings are.
    (project / ".gitattributes").write_text("* -text\n", encoding="utf-8")
    environment = os.environ | COMMIT
    for command in (["init", "--quiet"], ["add", "--all"], ["commit", "--quiet", "--message", "The edition"]):
        subprocess.run(["git", *command], cwd=project, env=environment, check=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--grapharch", default="grapharch", help="the GraphArch program (default: the one on the path)")
    parser.add_argument("--output", type=Path, default=Path("output/edition"), help="where the edition goes")
    arguments = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    with tempfile.TemporaryDirectory(prefix="commons-edition-") as folder:
        assemble(root, Path(folder))
        output = str(arguments.output.resolve())
        built = subprocess.run([arguments.grapharch, "build", "--offline", "--strict", folder, "--output", output])
    return built.returncode


if __name__ == "__main__":
    sys.exit(main())
