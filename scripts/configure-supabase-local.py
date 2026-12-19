#!/usr/bin/env python3
from pathlib import Path

path = Path("supabase/config.toml")
path.parent.mkdir(parents=True, exist_ok=True)
# Supabase CLI v2 may generate config.jsonc, which takes precedence over TOML.
# Remove that generated default so this CI-only TOML configuration is actually used.
jsonc_path = path.with_suffix(".jsonc")
if jsonc_path.exists():
    jsonc_path.unlink()
if not path.exists():
    path.write_text("""project_id = "mataemna-ci"

[api]
enabled = true
port = 54321
schemas = ["public", "graphql_public"]
extra_search_path = ["public", "extensions"]
max_rows = 1000

[db]
port = 54322
shadow_port = 54320
major_version = 17

[auth]
enabled = true
site_url = "http://127.0.0.1:3000"
additional_redirect_urls = ["http://127.0.0.1:3000"]
jwt_expiry = 3600
enable_signup = true

[auth.sms]
enabled = true
enable_confirmations = true
max_frequency = "1s"
otp_length = 6
otp_expiry = 300
""", encoding="utf-8")
lines = path.read_text(encoding="utf-8").splitlines()

def section_bounds(name):
    header = f"[{name}]"
    try:
        start = lines.index(header)
    except ValueError:
        return None
    end = next((i for i in range(start + 1, len(lines)) if lines[i].startswith("[")), len(lines))
    return start, end

bounds = section_bounds("auth.rate_limit")
rate_settings = {"token_verifications": "5"}
if bounds is None:
    lines += ["", "[auth.rate_limit]"] + [f"{key} = {value}" for key, value in rate_settings.items()]
else:
    start, end = bounds
    block = lines[start + 1:end]
    for key, value in rate_settings.items():
        prefix = f"{key} ="
        match = next((i for i, line in enumerate(block) if line.strip().startswith(prefix)), None)
        if match is None:
            block.append(f"{key} = {value}")
        else:
            block[match] = f"{key} = {value}"
    lines[start + 1:end] = block

bounds = section_bounds("auth.sms")
settings = {
    "enabled": "true",
    "enable_confirmations": "true",
    "max_frequency": '"1s"',
    "otp_length": "6",
    "otp_expiry": "5",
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

bounds = section_bounds("auth.sms.twilio")
twilio_settings = {
    "enabled": "true",
    "account_sid": '"placeholder"',
    "message_service_sid": '"placeholder"',
    "auth_token": '"placeholder"',
}
if bounds is None:
    lines += ["", "[auth.sms.twilio]"] + [f"{key} = {value}" for key, value in twilio_settings.items()]
else:
    start, end = bounds
    block = lines[start + 1:end]
    for key, value in twilio_settings.items():
        prefix = f"{key} ="
        match = next((i for i, line in enumerate(block) if line.strip().startswith(prefix)), None)
        if match is None:
            block.append(f"{key} = {value}")
        else:
            block[match] = f"{key} = {value}"
    lines[start + 1:end] = block
bounds = section_bounds("auth.sms.test_otp")
test_values = [
    '"15555550123" = "123456"',
    '"15555550124" = "654321"',
    '"15555550125" = "789012"',
    '"15555550126" = "345678"',
    '"15555550127" = "567890"',
]
if bounds is None:
    lines += ["", "[auth.sms.test_otp]"] + test_values
else:
    start, end = bounds
    lines[start + 1:end] = test_values

path.write_text("\n".join(lines) + "\n", encoding="utf-8")
print("Configured local-only Supabase test OTPs.")
