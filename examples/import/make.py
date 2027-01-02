#!/usr/bin/env python3
"""The documents the import is learnt on: a play as Word has it and one as a
printed PDF has it, each with the faults such files come with. Needs xetex and Noto Serif.
    python3 examples/import/make.py
"""
import pathlib, subprocess, tempfile, zipfile
from xml.sax.saxutils import escape

here = pathlib.Path(__file__).parent

# A sound taken for somebody, and a name once written without its dot.
WORD = {
    "tr": """Değirmenin Sesi
Yazan: Örnek Yazar

SAHNE 1
Değirmenin içi. Gece.

NİL: Duydun mu?
KEREM: Neyi?
NİL: Taş dönüyor.
KEREM: Taş on yıldır dönmedi.
SES: Uzaktan bir gıcırtı.
NIL: Al işte. Şimdi de mi duymadın?
KEREM: (fısıldar) Duydum.
NİL: Lambayı getir.

SAHNE 2
Değirmenin önü. Sabah.

KEREM: Kimse yokmuş.
NİL: Un var ama. Bak, yerde.
SES: Taş bir kez daha döner.
KEREM: Bunu kim öğüttü?""",
    "en": """The Sound of the Mill
By: Sample Writer

SCENE 1
Inside the mill. Night.

NELL: Did you hear that?
EDGAR: Hear what?
NELL: The stone is turning.
EDGAR: That stone hasn't turned in ten years.
SOUND: Something creaks, far off.
NEL: There. Didn't you hear it that time?
EDGAR: (whispers) I did.
NELL: Fetch the lamp.

SCENE 2
Outside the mill. Morning.

EDGAR: There was nobody.
NELL: There is flour, though. Look, on the ground.
SOUND: The stone turns once more.
EDGAR: Who ground this?""",
}

# A cover and a foreword before it, as a book has, and a name misprinted.
PDF = {
    "tr": [
        ["KAYIP ŞEMSİYE", "Örnek Yazar", "Tek Perde"],
        ["Bu oyun bir yaz akşamı, otobüs beklerken yazıldı. O akşam yağmur yağmadı ama durakta unutulmuş bir şemsiye vardı ve kimse ona dokunmadı.",
         "Oynayacak olanlara tek bir öğüdüm var: şemsiyeyi açmayın. Seyirci onu kendisi açar."],
        ["SAHNE 1", "(Bir otobüs durağı. Bankta siyah bir şemsiye.)", "LEYLA: Sizin mi?", "RIZA: Hayır. Ben de sizin sanmıştım.", "LEYLA: Ben yeni geldim.", "RIZA: O benden önce de buradaydı.",
         "LEYLA: Yağmur da yok ki.", "RİZA: Belki sahibi bizden çok şey biliyordur.", "LEYLA: Otobüs geliyor.", "RIZA: Siz binin. Ben biraz daha bakayım."],
    ],
    "en": [
        ["THE LOST UMBRELLA", "Sample Writer", "In One Act"],
        ["This play was written one summer evening, waiting for a bus. It did not rain that evening, but somebody had left an umbrella at the stop and nobody would touch it.",
         "I have one word of advice for those who play it: do not open the umbrella. The audience will open it for themselves."],
        ["SCENE 1", "(A bus stop. On the bench, a black umbrella.)", "LAURA: Is it yours?", "HENRY: No. I thought it was yours.", "LAURA: I have only just come.", "HENRY: It was here before me too.",
         "LAURA: It isn't even raining.", "HENRI: Perhaps whoever owns it knows more than we do.", "LAURA: Here is the bus.", "HENRY: You take it. I'll look a little longer."],
    ],
}

NS = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"'
HEAD = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
REL = "http://schemas.openxmlformats.org"


def docx(to, text):
    paras = "".join(f'<w:p><w:r><w:t xml:space="preserve">{escape(s)}</w:t></w:r></w:p>' if s else "<w:p/>" for s in text.split("\n"))
    files = {
        "[Content_Types].xml": f'{HEAD}<Types xmlns="{REL}/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>',
        "_rels/.rels": f'{HEAD}<Relationships xmlns="{REL}/package/2006/relationships"><Relationship Id="rId1" Type="{REL}/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>',
        "word/document.xml": f"{HEAD}<w:document {NS}><w:body>{paras}</w:body></w:document>",
    }
    with zipfile.ZipFile(to, "w", zipfile.ZIP_DEFLATED) as z:
        for name, body in files.items():
            z.writestr(zipfile.ZipInfo(name, (2027, 1, 1, 0, 0, 0)), body, zipfile.ZIP_DEFLATED)


def pdf(to, pages):
    cover, fore, play = pages
    tex = r"""\font\body="Noto Serif" at 11pt \font\big="Noto Serif" at 20pt \body \baselineskip=16pt
\pdfpagewidth=148mm \pdfpageheight=210mm \hsize=108mm \vsize=160mm \hoffset=-5mm \parindent=0pt \parskip=8pt
\nopagenumbers \vglue 4cm \centerline{\big %s}\bigskip\centerline{%s}\centerline{%s}\vfil\eject
\footline={\hfil\the\pageno\hfil} %s\vfil\eject %s\vfil\eject\bye""" % (*cover, "\n\n".join(fore), "\n\n".join(play))
    with tempfile.TemporaryDirectory() as d:
        (pathlib.Path(d) / "a.tex").write_text(tex, encoding="utf-8")
        subprocess.run(["xetex", "-interaction=batchmode", "a.tex"], cwd=d, check=True, stdout=subprocess.DEVNULL)
        to.write_bytes((pathlib.Path(d) / "a.pdf").read_bytes())


for lang in ("tr", "en"):
    docx(here / f"{lang}.docx", WORD[lang])
    pdf(here / f"{lang}.pdf", PDF[lang])
