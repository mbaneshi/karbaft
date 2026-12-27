import json, os, subprocess, sys, shutil
from pathlib import Path
H = Path(__file__).resolve().parent; R = Path('/home/user/karbaft-lb'); out = H / 'orders'; out.mkdir(exist_ok=True)
env = dict(os.environ, KARB_ETC=str(H/'etc'), KARB_LIB=str(H/'lib'), KARB_STATE=str(H/'state'), KARB_CTL=str(H/'bin/karb-ctl'), PATH=f"{H/'bin'}:{os.environ['PATH']}")
for d in ('etc','lib','state'): (H/d).mkdir(exist_ok=True)
FA = dict(city="ملایر‌آباد", address="کوچهٔ فرضی، پلاک ۱۲", hours="همه‌روزه ۱۰ تا ۲۲", mobile="09120000001", phone="02100000009")
EN = dict(city="Fictionville", address="12 Made-up Lane", hours="Arrive after 3 pm", mobile="09120000002", phone="02100000008")
AR = dict(city="مدينة الفرض", address="زقاق الخيال رقم ١٢", hours="كل يوم ١٠ – ٢٢", mobile="09120000003", phone="02100000007")
SITES = {  # trade: (language, details, name, long name, short name)
 'cafe': ('fa', FA, "کافه نارنج آزمایشی", "کافه و شیرینی‌پزی خانوادگی سپیدارهای کهن", "نی"),
 'guesthouse': ('en', EN, "Juniper Test House", "The Old Pomegranate Courtyard Guesthouse", "Om"),
 'gym': ('fa', FA, "باشگاه کوهسار فرضی", "باشگاه ورزشی و آمادگی جسمانی قله‌نوردان", "جم"),
 'plants': ('fa', FA, "گلخانهٔ شمعدانی فرضی", "گلخانه و فروشگاه گیاهان آپارتمانی سروناز", "مو"),
 'translator': ('ar', AR, "دار الفرض", "دار الأفق الواسع للترجمة المحلّفة والنشر", "نور"),
}
results = []
for trade, (lang, det, name, long_, short) in SITES.items():
    for kind, biz in (('main', {"business_name": name, **det}), ('long', {"business_name": long_, **det}), ('short', {"business_name": short, "mobile": det['mobile']})):
        site = f"{trade[:8]}-{kind}"
        o = {"order": 1, "site": site, "host": f"{site}.test", "trade": f"showcase-{trade}", "country": "IR", "language": lang, "business": biz}
        f = out / f"{site}.json"; f.write_text(json.dumps(o, ensure_ascii=False))
        r = subprocess.run([str(R/'deploy/karb-order'), str(f), '--binary', str(R/'target/debug/karb'), '--send', str(H/'bin/sender'), '--packs', str(R/'showcases')], env=env, capture_output=True, text=True)
        (out / f"{site}.log").write_text(r.stdout + r.stderr)
        lines = r.stdout.splitlines()
        p, x = sum(l.startswith('PASS') for l in lines), sum(l.startswith('FAIL') for l in lines)
        print(site, 'rc', r.returncode, 'pass', p, 'fail', x, *[l for l in (r.stdout + r.stderr).splitlines() if l.startswith(('FAIL', 'NOTE')) or (r.returncode and p == 0)][:6], sep='\n   ' if x or r.returncode else ' ')
