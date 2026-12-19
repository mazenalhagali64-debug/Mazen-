#!/usr/bin/env python3
from pathlib import Path

path = Path("supabase/config.toml")
lines = path.read_text(encoding="utf-8").splitlines()

def section_bounds(name):
    header = f"[{name}]"
    try:
        start = lines.index(header)
    except ValueError:
        return None
    end = next((i for i in range(start + 1, len(lines)) if lines[i].startswith("[")), len(lines))
    return start, end

bounds = section_bounds("auth.sms")
settings = {
    "enable_signup": "true",
    "enable_confirmations": "true",
    "max_frequency": '"1s"',
    "otp_length": "6",
    "otp_expiry": "300",
}
if bounds is None:
    lines += ["", "[auth.sms]"] + [f"{key} = {value}" for key, value in settings.items()]
else:
    start, end = bounds
    block = lines[start + 1:end]
    for key, value in settings.items():
        prefix = f"{key} ="
        match = next((i for i, line in enumerate(block) if line.strip().startswith(prefix)), None)
        if match is None:
            block.append(f"{key} = {value}")
        else:
            block[match] = f"{key} = {value}"
    lines[start + 1:end] = block

bounds = section_bounds("auth.sms.test_otp")
test_values = [
    '"+15555550123" = "123456"',
    '"+15555550124" = "654321"',
    '"+15555550125" = "789012"',
    '"+15555550126" = "345678"',
]
if bounds is None:
    lines += ["", "[auth.sms.test_otp]"] + test_values
else:
    start, end = bounds
    lines[start + 1:end] = test_values

path.write_text("\n".join(lines) + "\n", encoding="utf-8")
print("Configured local-only Supabase test OTPs.")
