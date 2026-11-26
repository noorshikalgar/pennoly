"""Fills an EMPTY Pennoly with a believable family, for trying it out and for
screenshots: three months of expenses, bills, budgets, plans and a shopping
list. Never point it at real data.

    python scripts/seed_demo.py [base-url]      (default http://127.0.0.1:8788)

Sign in afterwards as asha / demo-password-1 (admin) or rohan / demo-password-2.
"""

import http.cookiejar
import json
import random
import sys
import urllib.request
import uuid
from datetime import date

BASE = (sys.argv[1] if len(sys.argv) > 1 else "http://127.0.0.1:8788").rstrip("/")
random.seed(7)


class Client:
    def __init__(self):
        self.opener = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(http.cookiejar.CookieJar()))

    def call(self, method, path, body=None):
        data = json.dumps(body).encode() if body is not None else None
        req = urllib.request.Request(BASE + "/api" + path, data=data, method=method)
        if data is not None:
            req.add_header("content-type", "application/json")
        try:
            with self.opener.open(req) as res:
                text = res.read().decode()
                return json.loads(text) if text else None
        except urllib.error.HTTPError as e:
            raise SystemExit(f"{method} {path}: {e.code} {e.read().decode()}")


def month(offset):
    t = date.today()
    i = t.year * 12 + t.month - 1 + offset
    return f"{i // 12:04d}-{i % 12 + 1:02d}"


def day(m, d):
    return f"{m}-{d:02d}"


asha, rohan = Client(), Client()
if not asha.call("GET", "/setup")["needs_setup"]:
    raise SystemExit("This Pennoly already has accounts; the demo goes only into an empty one.")
me = asha.call("POST", "/setup", {"username": "asha", "display_name": "Asha Kulkarni", "password": "demo-password-1",
                                   "locale": "en", "household": "Kulkarni family"})
r = asha.call("POST", "/admin/users", {"username": "rohan", "display_name": "Rohan Kulkarni", "password": "demo-password-2"})
rohan.call("POST", "/auth/login", {"username": "rohan", "password": "demo-password-2"})
ASHA, ROHAN = me["id"], r["id"]
cats = {c["key"]: c["id"] for c in asha.call("GET", "/categories") if c["key"]}
today = date.today()


def entry(client, kind, cat, amount, when, note=None, book="family", paid_by=None, method=None):
    if when > today.isoformat():
        return
    client.call("PUT", f"/entries/{uuid.uuid4()}", {"kind": kind, "book": book, "amount": amount, "category_id": cats[cat],
                                                    "date": when, "note": note, "paid_by": paid_by, "method": method})


# Three months of everyday life (this month up to today).
for off in (-2, -1, 0):
    m = month(off)
    entry(asha, "income", "salary", 9500000, day(m, 1), "Salary", paid_by=ASHA)
    entry(rohan, "income", "salary", 7200000, day(m, 1), "Salary", paid_by=ROHAN)
    for d, amt, note in [(3, 412000, "Monthly kirana"), (11, 86000, "Vegetables"), (18, 92000, "Vegetables and fruit"), (25, 64000, "Milk and eggs")]:
        entry(random.choice([asha, rohan]), "expense", "groceries", amt + random.randint(-80, 120) * 100, day(m, d), note, method="upi")
    entry(rohan, "expense", "fuel", 250000 + random.randint(0, 40) * 1000, day(m, 7), "Petrol", paid_by=ROHAN, method="card")
    entry(asha, "expense", "dining", 180000 + random.randint(0, 60) * 1000, day(m, 14), "Dinner out", method="card")
    entry(asha, "expense", "transport", 64000, day(m, 9), "Metro card", method="upi")
    entry(rohan, "expense", "entertainment", 64900, day(m, 16), "OTT subscription", paid_by=ROHAN, method="card")
    entry(asha, "expense", "medical", 45000 + random.randint(0, 30) * 1000, day(m, 21), "Pharmacy", method="cash")
    entry(asha, "expense", "personal", 120000, day(m, 12), "Haircut and salon", book="personal")
    entry(rohan, "expense", "shopping", 349900, day(m, 19), "Running shoes", book="personal")

# Bills; past months paid.
bills = [
    ("Rent", "rent", 2500000, False, 1, 5, ROHAN),
    ("Electricity (MSEB)", "electricity", 180000, True, 1, 18, ASHA),
    ("Airtel fibre", "internet", 99900, False, 1, 10, ROHAN),
    ("Mobile recharge", "mobile", 59900, False, 1, 22, ASHA),
    ("Tata Play", "tv", 45000, False, 1, 1, ASHA),
    ("School fees", "education", 3800000, False, 3, 15, ASHA),
]
for name, cat, amount, variable, every, due, payer in bills:
    b = asha.call("POST", "/bills", {"name": name, "book": "family", "category_id": cats[cat], "amount": amount, "variable": variable,
                                     "every_months": every, "due_day": due, "start_month": month(-2), "paid_by": payer})
    for off in (-2, -1, 0):
        m = month(off)
        if (off < 0 or (off == 0 and due < today.day - 2)) and (every == 1 or off == -2):
            real = amount + (random.randint(-25, 40) * 1000 if variable else 0)
            asha.call("PUT", f"/bills/{b['id']}/payments/{m}", {"amount": real, "date": day(m, min(due, 28)), "paid_by": payer,
                                                              "method": "upi", "entry_id": str(uuid.uuid4())})

# Budgets and plans.
for cat, amount in [("groceries", 700000), ("dining", 300000), ("fuel", 350000)]:
    asha.call("PUT", "/budgets", {"book": "family", "category_id": cats[cat], "amount": amount})
asha.call("PUT", "/budgets", {"book": "family", "category_id": None, "amount": 9000000})
for name, cat, amount, off, note in [("Goa trip", "travel", 4500000, 1, "Flights and hotel, 4 nights"),
                                     ("Car insurance", "insurance", 1850000, 2, None),
                                     ("Aai's birthday", "gifts", 500000, 1, "Saree and dinner"),
                                     ("New phone for Rohan", "shopping", 3200000, 3, None)]:
    asha.call("POST", "/planned", {"name": name, "book": "family", "category_id": cats[cat], "amount": amount, "month": month(off), "note": note})

# A shop and this month's list.
shop = asha.call("POST", "/merchants", {"name": "Sharma Kirana", "phone": "98765 43210", "note": "Delivers after 5 pm"})
lst = asha.call("POST", "/lists", {"name": f"{date.today():%B} groceries", "month": month(0), "merchant_id": shop["id"]})
items = [("Atta", 10, "kg", "grains", True), ("Basmati rice", 5, "kg", "grains", False), ("Toor dal", 2, "kg", "pulses", False),
         ("Moong dal", 1, "kg", "pulses", True), ("Sunflower oil", 5, "l", "spices", False), ("Sugar", 2, "kg", "spices", False),
         ("Tea", 500, "g", "spices", True), ("Onion", 3, "kg", "vegetables", False), ("Potato", 2, "kg", "vegetables", False),
         ("Tomato", 1, "kg", "vegetables", False), ("Coriander leaves", 2, "pc", "vegetables", False), ("Milk", 2, "l", "dairy", False),
         ("Paneer", 400, "g", "dairy", False), ("Detergent", 1, "kg", "cleaning", False), ("Agarbatti", 1, "pack", "pooja", True)]
for i, (name, qty, unit, section, checked) in enumerate(items):
    client = asha if i % 2 else rohan
    client.call("PUT", f"/lists/{lst['id']}/items/{uuid.uuid4()}", {"name": name, "qty": qty, "unit": unit, "section": section, "checked": checked})

print(f"Demo family ready at {BASE}: sign in as asha / demo-password-1 or rohan / demo-password-2.")
