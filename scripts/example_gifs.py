#!/usr/bin/env python3
"""Draws the GIFs of examples/ anew, for when the preview's look changes.

    cargo build --release
    python3 scripts/example_gifs.py [name ...]      # all of them without a name

Needs Pillow, and `sculta` on the PATH (or its path in $SCULTA).
"""
import os
import struct
import subprocess
import sys
import tempfile

from PIL import GifImagePlugin, Image, ImageChops, ImageDraw, ImageFont

os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SCULTA = os.environ.get("SCULTA", "sculta")
TMP = tempfile.mkdtemp()

# One clip on its own: example (or scene + script), clip, camera, size, frames a second.
ONE = {
    "at": ("at", None, "yan", 420, 14),
    "hazir": ("hazir", None, None, 360, 14),
    "kol": ("kol.sculta kol.kpr", None, None, 360, 14),
    "kos": ("kos", "koş", None, 420, 14),
    "kos_tur": ("kos", "tur", None, 420, 14),
    "macera_tirman": ("macera", "macera", "sahne", 420, 12),
    "merdiven": ("merdiven", None, "yan", 400, 14),
    "muzik": ("muzik", None, None, 360, 14),
    "oda": ("oda.sculta oda.kpr", None, None, 360, 14),
    "pist": ("pist.sculta pist.kpr", None, None, 360, 14),
    "pist_kamera": ("pist.sculta pist_kamera.kpr", None, "kam", 360, 14),
    "robot": ("robot.sculta robot.kpr", None, None, 360, 14),
    "robot_selamla": ("robot.sculta robot_klipler.kpr", "selamla", None, 360, 14),
    "yuru": ("yuru", None, None, 480, 14),
    "yuru_kos": ("kos", "yuru_kos", None, 420, 14),
}

# Several side by side: how many in a row, size, frames (0: as long as the longest), and each
# one's clip (or several, a>b), label, camera; "+" before the clip plays it again and again.
MANY = {
    "aktar": (3, 266, 0, [
        ("+selamla", 'oyna "iskelet.glb" "selamla"', "capraz"),
        ("+koş", 'oyna ... "koş", yerinde', "capraz"),
        ("+yuvarlan", 'oyna ... "yuvarlan"', "yandan")]),
    "asili": (3, 266, 0, [
        ("duvar", "asıl, yanla duvar, çık", "duvardan"), ("ip", "tırman ip, in ip", "ipten")]),
    "bakis": (3, 266, 0, [
        ("izle", "izle kus", "karsi"), ("+anlat", 'konuş "...", elleriyle', "karsi"),
        ("vur", "vur eda", "yan")]),
    "binek": (3, 266, 0, [
        ("bin", "bin at; in at", "yan"), ("+sür_koş", "at: koş; bin at, üstünde", "yan"),
        ("şahlan", "at: şahlan", "yan")]),
    "binici": (3, 266, 0, [
        ("bin_in", "bin at; in at", "soldan"), ("akın", "koş; savur govde2, öl", "sagdan"),
        ("düş", "şahlan; öl, doğrul", "soldan")]),
    "donus": (3, 266, 0, [
        ("bekle>bekle_sol_180", "dönüş bekle, sol 180", "önden"),
        ("+yürü_sol", "dönüş yürü, sol", "önden"), ("+koş_sağ", "dönüş koş, sağ", "önden")]),
    "dovus": (3, 266, 0, [
        ("yumruklar", "vur; savun; sıyrıl; tekme, öl", "yandan"), ("ittir", "ittir", "yandan"),
        ("yere_ser", "yere-ser, kaldır", "yandan")]),
    "duvar": (3, 266, 0, [
        ("duvar_kasa", "aş duvar, çık kasa, atla", "duvardan"),
        ("çekmece", "aç cekmece, kapat cekmece", "cekmeceden"),
        ("kapı_çek", "aç kapi, çekerek", "kapidan")]),
    "gecis": (3, 266, 0, [
        ("+bekle>bekle>bekle_yürü>yürü>yürü", "bekle, bekle_yürü, yürü", "yan"),
        ("+yürü>yürü_koş>koş>koş>koş_yürü", "yürü, yürü_koş, koş, koş_yürü", "yan"),
        ("+koş>koş>koş_bekle>bekle>bekle_koş", "koş, koş_bekle, bekle, bekle_koş", "yan")]),
    "gunluk": (4, 200, 60, [
        ("+otur_iç", "otur, iç, kalk", "capraz"), ("+taşıyarak_yürü", "yürü + kucakla", "capraz"),
        ("+it", "it", "capraz"), ("+çek", "çek", "capraz"), ("+fırlat", "fırlat", "capraz"),
        ("+sinsi", "sinsi", "capraz"), ("+kutla", "kutla", "capraz"),
        ("+düş_kalk", "öl + doğrul", "capraz")]),
    "ikili": (3, 266, 0, [
        ("el_sıkış", "el-sık", "yandan"), ("çakış", "çak", "yandan"),
        ("kaldır", "öl, kaldır", "yandan")]),
    "iskelet": (4, 200, 48, [
        ("+yürü", "yürü", "yan"), ("+koş", "koş", "yan"), ("+vur", "vur", "yan"),
        ("+tekme", "tekme", "yan"), ("+atla", "atla", "yan"), ("+yuvarlan", "yuvarlan", "yan"),
        ("+selamla", "selamla", "yan"), ("öl", "öl", "yan")]),
    "kapi": (3, 266, 0, [
        ("kapıdan_geç", "aç kapi, kapat kapi", "kapidan"),
        ("sandık", "aç kapak, kapat kapak", "sandiktan"),
        ("kol", "aç salter, kapat salter", "salterden")]),
    "karakter": (4, 200, 42, [
        ("+bekle", "bekle", "capraz"), ("+vur", "vur", "capraz"), ("+savur", "savur", "capraz"),
        ("+tekme", "tekme", "yan"), ("+savun", "savun", "capraz"), ("+sarsıl", "sarsıl", "capraz"),
        ("+çömel", "çömel", "capraz"), ("+selamla", "selamla", "capraz"), ("+al", "al", "capraz"),
        ("öl", "öl", "capraz"), ("+atla", "atla", "yan"), ("+yuvarlan", "yuvarlan", "yan")]),
    "kilic": (3, 266, 0, [
        ("kalkan", "savur, savun; sapla, savun", "yandan"),
        ("kılıç_kılıca", "karşılıklı savur, savun", "yandan"),
        ("kaçış", "savur, çömel; sapla, öl", "yandan")]),
    "kurt": (3, 240, 44, [
        ("+yürü", "yürü", "yan"), ("+tırıs", "tırıs", "yan"), ("+koş", "koş", "yan"),
        ("+saldır", "saldır", "yan"), ("+şahlan", "şahlan", "yan"), ("+atla", "atla", "yan"),
        ("+ye", "ye", "yan"), ("+ulu", "ulu", "yan"), ("öl", "öl", "yan")]),
    "kusam": (3, 266, 0, [
        ("silah_değiştir", "kılıfla tüfek; silah-çek tabanca", "önden"),
        ("şarjör_değiştir", "duruş tüfek; doldur", "önden"),
        ("kılıç_kalkan_çek", "silah-çek kılıç-kalkan", "önden")]),
    "macera": (4, 200, 44, [
        ("+nişan_al", "nişan-al", "capraz"), ("+ateş", "ateş", "capraz"),
        ("+gerile", "gerile", "capraz"), ("+yanla", "yanla", "capraz"),
        ("+yanla_sol", "yanla, sol", "capraz"), ("+gerile_ateş", "gerile + ateş", "capraz"),
        ("+tırman", "tırman", "capraz"), ("+yüz", "yüz", "capraz")]),
    "okcu": (3, 266, 0, [
        ("ok_at", "ok-at ok govde2", "yandan"), ("kalkana", "ok-at ..., savun", "yandan"),
        ("ok_at", "yakından", "okcudan")]),
    "parkur": (3, 266, 0, [
        ("parkur", "koş, aş duvar, kay", "kosudan"), ("yüksek", "çık yuksek", "yuksekten"),
        ("kapı", "aç kapi, çekerek; kapat", "kapidan")]),
    "sarkan": (3, 266, 48, [
        ("+koş", "koş", "yakin"), ("dön", "dönüş", "yakin"),
        ("+flama", "rüzgar=(2.6,0,0)", "flama")]),
    "silahli": (3, 266, 0, [
        ("ateş", "duruş tüfek; ateş 3", "önden"),
        ("+koş_tüfek_yan_sol", "yön koş_tüfek, sol", "önden"),
        ("+yürü_kalkan", "duruş kılıç-kalkan", "önden")]),
    "suru": (3, 266, 0, [
        ("+koş", 'oyna "kurt.glb" "koş", yerinde', "capraz"),
        ("+şahlan", 'oyna ... "şahlan"', "capraz"), ("ye", 'oyna ... "ye"', "capraz")]),
    "tasima": (3, 266, 0, [
        ("kutu_taşı", "tut, yürü, bırak", "capraz"), ("kılıç", "tut, savur, bırak", "capraz"),
        ("top_at", "tut, fırlat", "capraz")]),
    "siper": (3, 266, 0, [
        ("çatışma", "siper; siperden-ateş; kalk", "yan"),
        ("siperden_sipere", "siper; sinsi, alçak; siper duvar", "duvarda"),
        ("siperde_öldü>otururken_öldü", "siper; öl; otur; öl, sağdan", "yan")]),
    "yarali": (3, 266, 0, [
        ("topalla>karnını_tut>kolunu_sar", "topalla; yaralı; sar", "yakin"),
        ("sürükle", "öl; sürükle eda 1.5", "yandan"),
        ("yardım", "sar eda", "capraz")]),
    "surus": (3, 266, 0, [
        ("sürerken_ateş", "ateş 4, camdan (sürücü)", "ustten"),
        ("yakından", "bir el direksiyonda", "tepe")]),
    "atlama": (3, 266, 0, [
        ("arabadan_arabaya", "bin araba2, atla, koltuk=sürücü", "ustten"),
        ("yakından", "atla (araçlar dururken)", "yakin"),
        ("motora_atla", "bin motor, atla", "motorcu")]),
    "yuzme": (3, 266, 0, [
        ("dal_kulaç_çık", "dal; kulaç; çık kenar2", "uzak"),
        ("su_bekle", "dal; su-bekle", "yakin"),
        ("kurbağalama", "dal; yüz", "uzak")]),
    "kurtarma": (3, 266, 0, [
        ("su_altı", "su-altı (sudan bakış)", "alttan"),
        ("kenara_tutun", "kenara-tutun; çık", "kenarda"),
        ("kurtarma", "boğul; kurtar", "kurtar")]),
    "ciftlik": (2, 266, 0, [
        ("odun_kes", "odun-kes balta 3", "onden"),
        ("kaz", "kaz kurek 3", "onden"),
        ("tirmikla", "tırmıkla tirmik 3", "karsi"),
        ("kova_tasi", "tut kova, sapından", "onden")]),
    "donus_yuk": (3, 266, 0, [
        ("kova", "tut kova, sapından; dön 180", "ust"),
        ("cuval", "tut cuval, omzunda; dön 180", "ust"),
        ("kutu", "tut kutu; dön 180; bırak", "ust")]),
    "at_don": (2, 340, 0, [
        ("don", "at: dön 180, dön sağ 90", "ust"),
        ("kose", "at: yön değiştirirken adımlarla döner", "ust")]),
    "yokus": (2, 340, 0, [
        ("tepe", "el arabası yokuş yukarı, yokuş aşağı", "yan"),
        ("tepe", "tekerlek yerde, araba eğimle eğilir", "arka")]),
    "merdiven_yuk": (2, 340, 0, [
        ("kova", "kova sapından, merdiven", "yan"),
        ("cuval", "çuval omzunda, merdiven", "yan"),
        ("kutu", "kutu iki elde; üstte bırakır", "yan"),
        ("sedye", "sedye basamaklarla eğilir", "ikili")]),
    "don": (2, 340, 0, [
        ("geri_don", "dön 180 (yerinde, adım adım)", "yan"),
        ("kose", "yön değiştirince adımlarla döner", "ust")]),
    "elarabasi": (2, 340, 0, [
        ("el_arabasi", "tut elarabasi, kollarından", "yan"),
        ("geri_don", "dön 180: dar bir kavisle itip çevirir", "ust")]),
    "sedye": (3, 266, 0, [
        ("sedye", "tut sedye, birlikte (ikisi de)", "yan"),
        ("kose", "öndeki yol yürür, arkadaki izler", "ust"),
        ("geri_don", "ikisi de dön 180: kavisle çevirir", "donus")]),
    "pas": (2, 340, 0, [
        ("pas", "tekme top govde2: yerde yuvarlanır", "yan"),
        ("pas", "öbürü ayağıyla durdurur, geri verir", "arka")]),
    "yakala": (2, 340, 0, [
        ("at_yakala", "fırlat top govde2: öbürü yakalar", "yan"),
        ("at_yakala", "yakalayan geri atar", "arka")]),
    "ver": (2, 340, 0, [
        ("kova_ver", "ver kova govde2: uzatır, öbürü alır", "yan"),
        ("kutu_ver", "iki elle tutulan kutu da elden ele", "capraz")]),
    "yuk": (3, 266, 0, [
        ("cuval_tasi", "tut cuval, omzunda", "yan"),
        ("su_dok", "tut kova, sapından; dök kova", "kovaci"),
        ("odun_yig", "bırak odun, üstüne=kutuk", "odunluk")]),
    "bakim": (3, 266, 0, [
        ("timar", "tımar at_govde", "yan"),
        ("yemle", "yemle at_govde", "bas"),
        ("yedek", "yedek at_govde", "uzak")]),
    "kizak": (3, 266, 0, [
        ("bin_ve_kos", "bin kizak, koltuk=ayakta", "yakin"),
        ("yolcu", "kurtlar çeker, önde yolcu", "uzak"),
        ("in", "giderken in kizak", "uzak")]),
    "arabaci": (3, 266, 0, [
        ("hayda", "dizgin-salla; atlar yürür", "arkadan"),
        ("dur", "dizgin-çek; atlar durur", "yandan"),
        ("iki_atla_dönemeç", "koşum araba -> at at2", "yandan")]),
    "atarabasi": (2, 266, 0, [
        ("bin_ve_sür", "koşum; bin araba; at yürür", "yandan"),
        ("dörtnala", "at koşar, iki yolcu", "yandan"),
        ("in", "in araba", "yakin"),
        ("düş", "öl, dışarı", "arkadan")]),
    "tekne": (2, 266, 0, [
        ("binip_kürek", "bin tekne; kürek kurek 3", "onden"),
        ("sudan_çek", "içeri-çek (sudan)", "ustten"),
        ("suya_düş", "öl, dışarı", "onden"),
        ("iskeleye_in", "in tekne", "yakin")]),
    "kacis": (3, 266, 0, [
        ("direksiyonu_kaptı", "öl; direksiyonu-kap", "ustten"),
        ("yakından", "direksiyonu-kap (yakından)", "tepe"),
        ("içeri_çekti", "içeri-çek govde, koltuk=arka-sol", "solyan")]),
    "yolculuk": (3, 266, 0, [
        ("arkadan_al", "tut canta; bırak canta (koltukta)", "ustten"),
        ("dışarı_itti", "ittir govde2, dışarı; doğrul", "arkadan"),
        ("arabadan_motora", "in araba; bin motor", "yandan")]),
    "pusu": (3, 266, 0, [
        ("sürücü_vuruldu", "öl: koltukta yığılır", "yandan"),
        ("kapıdan_düştü>arabayı_siper_al", "öl, dışarı; siper araba", "arkadan"),
        ("arkadan_ateş>motordan_düştü", "arka koltuktan ateş, camdan; motorda öl", "ustten")]),
    "araba": (3, 266, 0, [
        ("arabaya_bin>arabadan_in", "bin araba; koltuk=yolcu; in araba", "yakin"),
        ("sür>camdan_ateş>motorla_sür", "araba: yol ..., dön; ateş 3, camdan", "ustten"),
        ("motora_bin", "bin motor", "motorcu")]),
    "bomba": (3, 266, 0, [
        ("siperden_bomba", "gözetle; fırlat bomba, kemerden", "siperde"),
        ("dipçik_bıçak", "dipçik eda; bıçakla bicak eda, öl", "yandan"),
        ("koşarken_bomba", "koş; fırlat bomba, kemerden", "siperde")]),
    "baskin": (3, 266, 0, [
        ("baskın", "duruş tüfek; aç kapi; yürü yol, basamak", "yandan"),
        ("merdivenden_in", "yürü yol ..., basamak=0.18", "yandan"),
        ("çekerek_aç", "duruş tabanca; aç kapi, çekerek", "yakin")]),
    "vurulma": (3, 266, 0, [
        ("vuruldu_kafa>vuruldu_karın>vuruldu_bacak", "sarsıl, kafa; karın; bacak", "önden"),
        ("düş_kalk", "öl, arkadan; doğrul", "önden"),
        ("silahla_öldü", "duruş tüfek; öl, sağdan", "önden")]),
    "yonler": (3, 266, 0, [
        ("+yürü_yan_sol", "yön yürü, sol", "önden"), ("+koş_geri", "yön koş, geri", "önden"),
        ("+nişan_yan_sağ", "yön nişan, sağ", "önden")]),
    "yuz": (3, 266, 0, [
        ("konuş", 'konuş "Merhaba..."', "yuz"), ("+ifadeler", "ifade mutlu, kızgın...", "yuz"),
        ("parmaklar", "el yumruk, işaret...", "yakin")]),
}

# Cells lower than they are wide, where there is only sky and ground to lose.
LOW = {"karakter": 180, "kurt": 170}

# What a clip of gunluk.kimilti has in its scene besides, and goes without.
STOOL = "tabure"
BOX = ('kutu = box(0.34, 0.5, 0.3) | mat("karton", color=(0.75, 0.58, 0.36))'
       " | move(0.4, 0, 1.15)\n")
CRATE = ('sandik = box(0.6, 0.8, 1.35) | mat("sandik", color=(0.6, 0.45, 0.28))'
         " | move(0.98, 0, 0.675)\n")


def draw(source, out, clip, camera, size, fps):
    files = [f"examples/{f}" if "/" not in f else f for f in source.split()]
    glb = f"{TMP}/a.glb"
    if len(files) == 2:
        scene = f"{TMP}/scene.glb"
        subprocess.run([SCULTA, "eval", "--scene", "-o", scene, files[0]], check=True,
                       capture_output=True)
        what = ["anim", scene, files[1]]
    else:
        one = files[0] if files[0].endswith(".kimilti") else files[0] + ".kimilti"
        what = ["build", one, "--sculta", SCULTA]
    if source == "muzik":
        what += ["--muzik", "examples/ornek_sarki.wav"]
    more = (["--clip", clip] if clip else []) + (["--camera", camera] if camera else [])
    subprocess.run(
        ["target/release/kimilti", *what, "-o", glb, "--gif", out, "--gif-fps", str(fps),
         "--gif-size", str(size), "-q", *more], check=True)


def frames(source, clip, camera, size):
    draw(source, f"{TMP}/a.gif", clip, camera, size, 12)
    gif = Image.open(f"{TMP}/a.gif")
    out = []
    for k in range(gif.n_frames):
        gif.seek(k)
        out.append(gif.convert("RGB"))
    return out


def daily(clip):
    """gunluk.kimilti with only what this clip needs in the scene."""
    text = open("examples/gunluk.kimilti", encoding="utf-8").read()
    if clip != "otur_iç":
        text = "\n".join(line for line in text.split("\n") if not line.startswith(STOOL))
    if clip == "taşıyarak_yürü":
        text = text.replace("camera(", BOX + "camera(", 1)
        text = text.replace("\n\nklip", "\nbağla kutu -> govde\n\nklip", 1)
    if clip in ("it", "çek"):
        text = text.replace("camera(", CRATE + "camera(", 1)
    with open(f"{TMP}/daily.kimilti", "w", encoding="utf-8") as f:
        f.write(text)
    return f"{TMP}/daily.kimilti"


def label_font():
    for f in ("DejaVuSans-Bold.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
              "arialbd.ttf", "Arial Bold.ttf"):
        try:
            return ImageFont.truetype(f, 13)
        except OSError:
            pass
    sys.exit("no font with Turkish letters found; install DejaVu Sans")


def write(path, pages, table, delay):
    """All frames with one table of colours, each with only what changed in it."""
    same = 255
    size = pages[0].size
    with open(path, "wb") as f:
        f.write(b"GIF89a" + struct.pack("<HH", *size) + b"\xf7\0\0")
        f.write(bytes(table.getpalette()[:768]).ljust(768, b"\0"))
        f.write(b"\x21\xff\x0bNETSCAPE2.0\x03\x01\0\0\0")
        last = None
        for page in pages:
            # Not there where the difference to the frame before is nothing.
            new = page
            if last:
                changed = ImageChops.difference(page.convert("RGB"), last.convert("RGB"))
                r, g, b = changed.split()
                most = ImageChops.lighter(ImageChops.lighter(r, g), b)
                mask = most.point(lambda v: 255 * (v > 0))
                new = page.copy()
                new.paste(same, (0, 0, *size), ImageChops.invert(mask))
            f.write(b"\x21\xf9\x04\x05" + struct.pack("<HBB", delay, same, 0))
            for part in GifImagePlugin.getdata(new):
                f.write(part)
            last = page
        f.write(b";")


def several(name):
    row, size, count, parts = MANY[name]
    tall = LOW.get(name, size)
    top = max(20, (size - tall + 20) // 2)
    got = []
    for clip, label, camera in parts:
        again, clip = clip.startswith("+"), clip.lstrip("+")
        source = daily(clip) if name == "gunluk" else name
        # Clips one after the other: the end of each is the beginning of the next.
        all_ = [f for one in clip.split(">") for f in frames(source, one, camera, size)[:-1]] \
            if ">" in clip else frames(source, clip, camera, size)
        got.append((all_, label, again))
    count = count or max(len(f) for f, _, _ in got) + 6
    across = min(row, len(parts))
    font = label_font()
    pages = []
    for k in range(count):
        page = Image.new("RGB", (across * size, (len(parts) + row - 1) // row * tall), (41, 46, 57))
        pen = ImageDraw.Draw(page)
        for i, (all_, label, again) in enumerate(got):
            x, y = i % row * size, i // row * tall
            f = all_[k % len(all_) if again else min(k, len(all_) - 1)]
            page.paste(f.crop((0, top, size, top + tall - 20)), (x, y + 20))
            pen.text((x + 7, y + 2), label, (255, 255, 255), font=font)
        pages.append(page)
    # One table of colours for all of it, out of a few moments.
    few = [pages[i * (count - 1) // 5] for i in range(6)]
    strip = Image.new("RGB", (few[0].width, few[0].height * 6))
    for i, p in enumerate(few):
        strip.paste(p, (0, i * p.height))
    table = strip.quantize(80, dither=0)
    flat = [p.quantize(palette=table, dither=0) for p in pages]
    write(f"examples/{name}.gif", flat, table, 8)


for name in sys.argv[1:] or sorted([*ONE, *MANY]):
    if name in ONE:
        source, clip, camera, size, fps = ONE[name]
        draw(source, f"examples/{name}.gif", clip, camera, size, fps)
    else:
        several(name)
    print(f"{name}.gif {os.path.getsize(f'examples/{name}.gif') // 1024} KB", flush=True)
