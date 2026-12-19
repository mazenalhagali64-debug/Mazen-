from pathlib import Path
import re
import sys

root = Path(sys.argv[1]).resolve()
app = root / "apps/customer/src/App.tsx"
lines = app.read_text().splitlines()
seen = set()
out = []
for line in lines:
    match = re.match(r"^\s*const\s+\[(otp|otpSent|verifiedPhone),", line)
    if match:
        name = match.group(1)
        if name in seen:
            continue
        seen.add(name)
    out.append(line)
app.write_text("\n".join(out) + "\n")
missing = {"otp", "otpSent", "verifiedPhone"} - seen
if missing:
    raise SystemExit("Missing customer OTP state declarations: " + ", ".join(sorted(missing)))
print("Customer OTP state declarations are unique.")
