import sqlite3, json, tempfile
from pathlib import Path
with tempfile.TemporaryDirectory(dir=Path(__file__).parent / "local-build") as tmp:
    p = Path(tmp) / "fixture.sqlite3"
    with sqlite3.connect(p) as db:
        db.execute("CREATE TABLE sample (id INTEGER PRIMARY KEY, label TEXT)")
        db.execute("INSERT INTO sample VALUES (?, ?)", (1, "seed"))
        db.commit()
        db.execute("INSERT INTO sample VALUES (?, ?)", (2, "rollback"))
        db.rollback()
        assert db.execute("SELECT count(*) FROM sample").fetchone()[0] == 1
    db.close()
    ro = sqlite3.connect(p.as_uri() + "?mode=ro", uri=True)
    try:
        assert ro.execute("SELECT label FROM sample WHERE id=?", (1,)).fetchone()[0] == "seed"
        try:
            ro.execute("DELETE FROM sample")
        except sqlite3.OperationalError:
            pass
        else:
            raise AssertionError("read-only write unexpectedly succeeded")
    finally:
        ro.close()
print(json.dumps({"engine":"SQLite", "version":sqlite3.sqlite_version, "checks":["transaction rollback","parameterized read","read-only connection rejected write"],"status":"PASS"}))