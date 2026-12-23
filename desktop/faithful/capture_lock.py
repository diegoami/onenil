"""T84: authenticate historical runtime locks with bounded, named graph extensions (the engine's sha2 edge; T199's season crate).

Current desktop/raster tests still run --locked. Old captures retain their
producing lock; no package version/checksum change is accepted as equivalent.
"""
import hashlib
import re
import subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
CURRENT=ROOT/'desktop/faithful/Cargo.lock'

# [designed: T199] the one local package the window gained, and the desktop crate's edge to it
SEASON=(b'[[package]]\nname = "onenil-season"\nversion = "0.1.0"\ndependencies = [\n'
        b' "onenil-campaign",\n "onenil-engine",\n]\n\n')
SEASON_EDGE=b' "onenil-season",\n'

def package(lock,name):
    return re.search(rb'(?ms)^\[\[package\]\]\nname = "'+name+rb'"\n.*?(?=^\[\[package\]\]|\Z)',lock)

def without_edge(lock,name,edge):
    """`lock` with `edge` taken out of package `name`, where it must stand exactly once."""
    match=package(lock,name)
    if match is None or match.group().count(edge)!=1:return None
    return lock[:match.start()]+match.group().replace(edge,b'',1)+lock[match.end():]

def without_season(lock):
    if lock.count(SEASON)!=1:return None
    return without_edge(lock.replace(SEASON,b'',1),b'onenil-desktop',SEASON_EDGE)

def compatible(current,historical):
    if current==historical:return True
    # undo the classified extensions, newest first; the result must be the historical lock byte for byte
    before=without_season(current)
    if before is None:before=current
    elif before==historical:return True
    return without_edge(before,b'onenil-engine',b' "sha2",\n')==historical

def capture_lock_digest(record):
    producer=record['producer']
    assert re.fullmatch('[0-9a-f]{40}',producer),'invalid historical producer'
    historical=subprocess.check_output(['git','-C',str(ROOT),'show',producer+':desktop/faithful/Cargo.lock'])
    digest=hashlib.sha256(historical).hexdigest()
    assert record['runtime']['cargo_lock_sha256']==digest,'producing runtime lock differs'
    assert compatible(CURRENT.read_bytes(),historical),'unclassified desktop dependency change'
    return digest
