-- A file of logins of form 4, as the program wrote it before there were
-- agents (B-18): what SQLite says of it, whole. What its people hold is made
-- up, "made up: ..." in the test that opens it; only fingerprints are here.
PRAGMA foreign_keys = OFF;
BEGIN TRANSACTION;
PRAGMA user_version = 4;
CREATE TABLE earlier (
    value TEXT PRIMARY KEY, session INTEGER NOT NULL REFERENCES session(id) ON DELETE CASCADE,
    until INTEGER NOT NULL
) STRICT;
INSERT INTO "earlier" VALUES('sha256:bf83504a50d61d8fe5192ff3fd831d4cdf0eb17902a00455d653f516fccd9d30',1,1960);
CREATE TABLE invitation (
    secret TEXT PRIMARY KEY, entity TEXT NOT NULL UNIQUE, login TEXT NOT NULL REFERENCES login(id),
    made INTEGER NOT NULL, used INTEGER NOT NULL DEFAULT 0
) STRICT;
INSERT INTO "invitation" VALUES('sha256:af3553bd4fd361b6170a2fd00031bb754dae17946a5f2b793667d54060138514','invitation 1','e1dd2a794a1b6a7c9557063f6a9c2f38',1000,1);
INSERT INTO "invitation" VALUES('sha256:5d327839fd32ede27ad1ae6d367620915916ced8191b98bc422346b263e95eaa','invitation 2','267d09088312b732e4b4b827bb932cfb',1000,0);
CREATE TABLE login (
    id TEXT PRIMARY KEY, failures INTEGER NOT NULL DEFAULT 0,
    wait_from INTEGER NOT NULL DEFAULT 0, wait_until INTEGER NOT NULL DEFAULT 0
) STRICT;
INSERT INTO "login" VALUES('e1dd2a794a1b6a7c9557063f6a9c2f38',0,0,0);
INSERT INTO "login" VALUES('267d09088312b732e4b4b827bb932cfb',1,0,0);
CREATE TABLE mapped (
    login TEXT NOT NULL REFERENCES login(id), kernel TEXT NOT NULL, entity TEXT NOT NULL,
    PRIMARY KEY (login, kernel), UNIQUE (kernel, entity)
) STRICT;
INSERT INTO "mapped" VALUES('e1dd2a794a1b6a7c9557063f6a9c2f38','main','sari');
INSERT INTO "mapped" VALUES('267d09088312b732e4b4b827bb932cfb','main','budi');
CREATE TABLE passkey (
    handle TEXT PRIMARY KEY, login TEXT NOT NULL REFERENCES login(id), owner TEXT NOT NULL UNIQUE,
    credential TEXT NOT NULL UNIQUE, key TEXT NOT NULL,
    request_key TEXT NOT NULL, invitation TEXT, live INTEGER NOT NULL DEFAULT 0,
    entity TEXT NOT NULL UNIQUE, made INTEGER NOT NULL, used INTEGER NOT NULL
) STRICT;
INSERT INTO "passkey" VALUES('handle 1','e1dd2a794a1b6a7c9557063f6a9c2f38','owner 1','credential 1','{}','key 1','invitation 1',1,'entity 1',0,0);
INSERT INTO "passkey" VALUES('handle 2','e1dd2a794a1b6a7c9557063f6a9c2f38','owner 2','credential 2','{}','key 2',NULL,1,'entity 2',0,0);
INSERT INTO "passkey" VALUES('handle 3','e1dd2a794a1b6a7c9557063f6a9c2f38','owner 3','credential 3','{}','key 3',NULL,0,'entity 3',0,0);
CREATE TABLE revoking (
    handle TEXT PRIMARY KEY REFERENCES passkey(handle) ON DELETE CASCADE,
    request_key TEXT NOT NULL, actor TEXT NOT NULL, reason TEXT,
    invitation TEXT, invitation_key TEXT
) STRICT;
INSERT INTO "revoking" VALUES('handle 2','key','sari','lost',NULL,NULL);
CREATE TABLE session (
    id INTEGER PRIMARY KEY, login TEXT NOT NULL REFERENCES login(id),
    value TEXT NOT NULL UNIQUE, made INTEGER NOT NULL,
    since INTEGER NOT NULL, used INTEGER NOT NULL, closed INTEGER NOT NULL DEFAULT 0
) STRICT;
INSERT INTO "session" VALUES(1,'e1dd2a794a1b6a7c9557063f6a9c2f38','sha256:a1c85f4f0acf4401d48d371a96f36cfc9bb01f6d3913bb0c2a1549a82af8c4dd',1900,1000,1900,0);
COMMIT;
