#!/usr/bin/env python3
"""Unpack Android library dependencies (.aar/.jar) and merge their manifests, for build.sh.

    aars.py <deps dir> <work dir> <app manifest> <merged manifest out> <application id>

Writes into <work dir>:
  jars.txt      every classes.jar / bundled jar / plain .jar, one per line
  resdirs.txt   every library res/ directory that has resources
  packages.txt  colon-separated library package names (for aapt2 --extra-packages)

The manifest merge covers what Play Billing and its dependencies declare: permissions, <queries>,
and <application> children (activities, services, receivers, providers, meta-data). Duplicates are
dropped (providers with the same name have their meta-data combined), tools:* attributes are removed
and ${applicationId} is filled in. That is the subset of Gradle's manifest merger this app needs.
"""
import os
import sys
import zipfile
import xml.etree.ElementTree as ET

A = "http://schemas.android.com/apk/res/android"
T = "http://schemas.android.com/tools"
ET.register_namespace("android", A)
ET.register_namespace("tools", T)
NAME = f"{{{A}}}name"


def strip_tools(el):
    for k in [k for k in el.attrib if k.startswith(f"{{{T}}}")]:
        del el.attrib[k]
    for c in list(el):
        if c.get(f"{{{T}}}node") == "remove":
            el.remove(c)
        else:
            strip_tools(c)


def main():
    deps, work, app_manifest, out_manifest, app_id = sys.argv[1:6]
    os.makedirs(work, exist_ok=True)
    jars, resdirs, packages, manifests = [], [], [], []
    for f in sorted(os.listdir(deps)):
        path = os.path.join(deps, f)
        if f.endswith(".jar"):
            jars.append(path)
        elif f.endswith(".aar"):
            d = os.path.join(work, f[:-4])
            with zipfile.ZipFile(path) as z:
                z.extractall(d)
            cj = os.path.join(d, "classes.jar")
            if os.path.exists(cj):
                jars.append(cj)
            libs = os.path.join(d, "libs")
            if os.path.isdir(libs):
                jars += [os.path.join(libs, j) for j in sorted(os.listdir(libs)) if j.endswith(".jar")]
            res = os.path.join(d, "res")
            if os.path.isdir(res) and any(files for _, _, files in os.walk(res)):
                resdirs.append(res)
            m = os.path.join(d, "AndroidManifest.xml")
            if os.path.exists(m):
                txt = open(m, encoding="utf-8").read().replace("${applicationId}", app_id)
                root = ET.fromstring(txt)
                pkg = root.get("package")
                if pkg and pkg not in packages:
                    packages.append(pkg)
                manifests.append(root)

    app = ET.parse(app_manifest)
    root = app.getroot()
    application = root.find("application")
    perms = {p.get(NAME) for p in root.findall("uses-permission") + root.findall("permission")}
    queries = root.find("queries")
    seen = {(c.tag, c.get(NAME)): c for c in application}
    for lib in manifests:
        strip_tools(lib)
        for p in lib.findall("permission"):
            if p.get(NAME) not in perms:
                perms.add(p.get(NAME))
                root.insert(list(root).index(application), p)
        for p in lib.findall("uses-permission"):
            if p.get(NAME) not in perms:
                perms.add(p.get(NAME))
                root.insert(list(root).index(application), p)
        q = lib.find("queries")
        if q is not None and len(q):
            if queries is None:
                queries = ET.Element("queries")
                root.insert(list(root).index(application), queries)
            for c in q:
                queries.append(c)
        la = lib.find("application")
        if la is None:
            continue
        for c in la:
            key = (c.tag, c.get(NAME))
            if key in seen:
                # same component declared twice (e.g. androidx.startup's provider): combine meta-data
                have = {m.get(NAME) for m in seen[key]}
                for m in c:
                    if m.get(NAME) not in have:
                        seen[key].append(m)
                continue
            seen[key] = c
            application.append(c)
    ET.indent(app, space="    ")
    app.write(out_manifest, encoding="utf-8", xml_declaration=True)

    with open(os.path.join(work, "jars.txt"), "w") as f:
        f.write("\n".join(jars) + "\n")
    with open(os.path.join(work, "resdirs.txt"), "w") as f:
        f.write("\n".join(resdirs) + ("\n" if resdirs else ""))
    with open(os.path.join(work, "packages.txt"), "w") as f:
        f.write(":".join(packages))
    print(f"    {len(jars)} jars, {len(resdirs)} resource dirs, {len(packages)} packages")


if __name__ == "__main__":
    main()
