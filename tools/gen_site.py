#!/usr/bin/env python3
"""Regenerates the language parts of docs/index.html: the nav, hreflang links, the sections of the 19 added
languages and the script maps.  The 8 original sections are kept (they only get the automation bullet).
Usage: python3 -I tools/gen_site.py"""
import re, sys, datetime
from pathlib import Path
root = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(root / "tools"))
import site_data as S

NAMES = {"ro": "Română", "en": "English", "fr": "Français", "it": "Italiano", "es": "Español", "pt": "Português",
         "de": "Deutsch", "hu": "Magyar"}
for k, v in S.D.items():
    NAMES[k] = v[0]
B0 = {
 "ro": "Pornește singur: <code>porumbel install</code> îl lansează la autentificare, telefonul găsește calculatorul fără adresă IP, iar o aplicație Android încarcă fiecare poză nouă.",
 "en": "Runs by itself: <code>porumbel install</code> starts it at login, the phone finds the computer without an IP address, and an Android app uploads every new photo.",
 "fr": "Fonctionne tout seul : <code>porumbel install</code> le lance à l'ouverture de session, le téléphone trouve l'ordinateur sans adresse IP et une appli Android envoie chaque nouvelle photo.",
 "it": "Funziona da solo: <code>porumbel install</code> lo avvia al login, il telefono trova il computer senza indirizzo IP e un'app Android invia ogni nuova foto.",
 "es": "Funciona solo: <code>porumbel install</code> lo inicia al iniciar sesión, el teléfono encuentra el ordenador sin dirección IP y una app de Android sube cada foto nueva.",
 "pt": "Funciona sozinho: <code>porumbel install</code> arranca-o no início de sessão, o telemóvel encontra o computador sem endereço IP e uma app Android envia cada foto nova.",
 "de": "Läuft von selbst: <code>porumbel install</code> startet es bei der Anmeldung, das Telefon findet den Computer ohne IP-Adresse, und eine Android-App lädt jedes neue Foto hoch.",
 "hu": "Magától fut: a <code>porumbel install</code> bejelentkezéskor elindítja, a telefon IP-cím nélkül megtalálja a számítógépet, és egy Android-alkalmazás feltölt minden új fotót.",
}
CMD = [("porumbel", 1), ("porumbel qr", 2), ("porumbel --adb", 3), ("porumbel --watch ~/Syncthing/OpenCamera", 4),
       ("porumbel doctor", 5)]
BASE = "https://github.com/chiuta/PORUMBEL"

def section(l, v):
    d = dict(zip(S.FIELDS, v))
    pre = "\n".join(c.ljust(42) + " " + d["k%d" % n] for c, n in CMD)
    rtl = ' dir="rtl"' if d["dir"] == "rtl" else ""
    return f'''<section lang="{l}"{rtl} data-l="{l}">
<h1>PORUMBEL</h1>
<p class="tag">{d["tag"]}</p>
<p>{d["intro"]}</p>
<div class="card"><b>{d["c1t"]}</b><ol><li>{d["c1a"]}</li><li>{d["c1b"]}</li><li>{d["c1c"]}</li></ol></div>
<pre>{pre}</pre>
<div class="card"><b>{d["c2t"]}</b><ul><li>{d["b0"]}</li><li>{d["b1"]}</li><li>{d["b2"]}</li><li>{d["b3"]}</li><li>{d["b4"]}</li></ul></div>
<div class="card"><b>{d["dlt"]}</b><p>{d["dl"]} <a href="{BASE}/releases">{d["rel"]}</a> {d["apk"]}</p><p class="alpha"><b>{d["alB"]}</b> {d["alT"]}</p></div>
<p class="links"><a href="{BASE}/blob/main/docs/SETUP.md">{d["l1"]}</a> · <a href="{BASE}/blob/main/README.md">{d["l2"]}</a> · <a href="{BASE}">{d["l3"]}</a></p>
<p class="mut">{d["mut"]}</p>
</section>
'''

p = root / "docs" / "index.html"
h = p.read_text(encoding="utf-8")
new = [l for l in S.LANG_ORDER if l in S.D]
# 1. drop previously generated sections, then append fresh ones
h = re.sub(r'<section lang="(%s)"[^>]*>.*?</section>\n?' % "|".join(new), "", h, flags=re.S)
h = h.replace("</main>", "".join(section(l, S.D[l]) for l in new) + "</main>", 1)
# 2. automation bullet + riscv64 + licence in the 8 original sections
for l, b0 in B0.items():
    m = re.search(r'<section lang="%s" data-l="%s">.*?</section>' % (l, l), h, flags=re.S)
    sec = m.group(0)
    if "porumbel install" not in sec:
        sec = sec.replace("<ul><li>", "<ul><li>" + b0 + "</li><li>", 1)
    sec = re.sub(r"armv7;", "armv7, riscv64;", sec, count=1) if "riscv64" not in sec else sec
    sec = re.sub(r"licen[çcz]a MIT|MIT licen[cs]e|licența MIT|licence MIT|licencia MIT|MIT-Lizenz|MIT-licenc", lambda x: x.group(0).replace("MIT", "Apache-2.0"), sec)
    h = h.replace(m.group(0), sec)
# 3. nav, hreflang, script maps
nav = "".join(f'<a href="#{l}" data-go="{l}" hreflang="{l}">{NAMES[l]}</a>' for l in S.LANG_ORDER)
h = re.sub(r'(<nav aria-label="Language">).*?(</nav>)', lambda m: m.group(1) + nav + m.group(2), h, count=1, flags=re.S)
alts = "".join(f'<link rel="alternate" hreflang="{l}" href="https://porumbel.chiuta.ro/#{l}">' for l in S.LANG_ORDER)
h = re.sub(r'(?:<link rel="alternate" hreflang="[^"]+" href="[^"]+">\s*)+', alts + "\n", h, count=1)
def get(l, key):
    if l in S.D: return dict(zip(S.FIELDS, S.D[l]))[key]
    return None
ti = re.search(r'TI=(\{.*?\}),DE=', h, flags=re.S); de = re.search(r'DE=(\{.*?\});\n', h, flags=re.S)
import json
TI = json.loads(ti.group(1)); DE = json.loads(de.group(1))
for l in new:
    TI[l] = get(l, "title"); DE[l] = get(l, "desc")
dump = lambda d: json.dumps({k: d[k] for k in S.LANG_ORDER}, ensure_ascii=False, separators=(",", ":"))
h = re.sub(r'var L=\[[^\]]*\]', "var L=" + json.dumps(S.LANG_ORDER), h, count=1)
h = h.replace(ti.group(0), "TI=" + dump(TI) + ",DE=", 1).replace(de.group(0), "DE=" + dump(DE) + ";\n", 1)
# 4. css for right-to-left text and code
if "section[dir=rtl]" not in h:
    h = h.replace("footer{", "pre,code{direction:ltr;unicode-bidi:isolate;text-align:left}\nsection[dir=rtl]{text-align:right}\nfooter{", 1)
h = re.sub(r'(<meta name="last-updated" content=")[^"]*', lambda m: m.group(1) + datetime.date.today().isoformat(), h, count=1)
p.write_text(h, encoding="utf-8")
print("languages:", len(S.LANG_ORDER), "sections:", h.count("<section "))
