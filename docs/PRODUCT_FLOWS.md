# Product Flows (proposed)

1. **Website visit:** visitor lands; OS detected as a convenience; matching installer prioritized; platform can be manually changed.
2. **Download:** only installers with an available, verified artifact are offered as downloads; others show "not yet available". A download is recorded but is not an entitlement.
3. **Entitlement / purchase:** if the OS's free allocation (25) remains, claim a free entitlement; otherwise pay (price from admin config), verified server-side; email collected for receipt and recovery.
4. **Desktop onboarding:** install, start service, minimal UI shows entitlement status and a pairing code/QR.
5. **Mobile pairing:** install the free app, scan/enter code, verify identity on both devices, confirm on desktop. Until then the app offers no agent control.
6. **Agent control:** desktop detects a supported agent session; mobile shows status; permission requests and questions arrive as notifications; user approves/denies/answers; cancel supported work.
7. **Revocation:** user revokes a device from desktop (or mobile); access ends immediately.
