# คู่มือการใช้งาน Freefall บน Windows (ปรับปรุงสำหรับ Gemini & ภาษาไทย)

## สิ่งที่ปรับปรุงเพิ่มเข้ามาสำหรับ Windows

1. **Drive Mode Consent (เปิดใช้ `--mode drive` อย่างปลอดภัย)**
   - ปรับ `clients/core/src/runner.rs` ให้รองรับ `--mode drive` เมื่อผู้ใช้ระบุ `--accept-drive` อย่างชัดเจน (ค่าเริ่มต้นยังคงปฏิเสธเพื่อความปลอดภัย)
   - บน Windows จะมีหน้าต่าง **MessageBoxW** ยืนยันก่อนเริ่มควบคุมเมาส์และคีย์บอร์ดจริงทุกครั้ง (ยกเว้นส่ง `--yes`) โดยตั้งปุ่มเริ่มต้นเป็น **No**
   - กด **Esc สองครั้ง** เพื่อหยุดทันที

2. **GUI / System Tray แบบเต็มรูปแบบ (ไม่มีหน้าต่าง CMD เด้ง)**
   - อัปเกรด [`packaging/Freefall-Tray.ps1`](packaging/Freefall-Tray.ps1) เป็นหน้าต่าง Native WinForms โทนมืด มี **ช่องแสดงผลลัพธ์ (Output Log) ในตัวแบบ UTF-8**, ปุ่ม **Run Task (`Ctrl+Enter`)**, **Stop**, **Start / Stop Brain** พร้อมจุดบอกสถานะ, ตัวเลือก **อยู่บนสุดเสมอ**, ตัวเลือกโหมด (`dry-run`, `background`, `guide`, `drive`), ช่องระบุ Private App และปุ่มเปิด Config
   - รันทั้ง Brain และ `freefall-windows.exe` แบบซ่อนหน้าต่าง (`CreateNoWindow = $true`) ไม่มีหน้าต่าง CMD ดำๆ เด้งรบกวน
   - เพิ่ม [`packaging/Freefall.vbs`](packaging/Freefall.vbs) สำหรับดับเบิลคลิกเปิด GUI แบบเงียบสนิท (ไม่มีหน้าต่าง CMD แวบขึ้นมา)
   - กดปิดหน้าต่าง (`X`) จะซ่อนลงไปที่ System Tray

3. **รองรับภาษาไทยได้ดีขึ้น**
   - ปรับปรุง `pace_typing()` ใน [`src/keys.rs`](src/keys.rs) ให้รวมสระบน/ล่าง และวรรณยุกต์ไทย (`ั`, `ิ`, `ี`, `ึ`, `ื`, `ุ`, `ู`, `็`, `่`, `้`, `๊`, `๋`, `์` ฯลฯ) เข้ากับพยัญชนะฐานใน `SendInput` ครั้งเดียวกัน ไม่ถูกตัดแบ่งด้วย delay 15 ms ทีละตัวอักษร
   - ช่วยให้พิมพ์ภาษาไทยเร็วขึ้นและลดอาการพยางค์แยกในบางโปรแกรมบน Windows

4. **ตั้งค่าเริ่มต้นให้เหมาะกับ Google Gemini**
   - เพิ่ม [`packaging/config.gemini-windows.toml`](packaging/config.gemini-windows.toml) ตั้งค่าเริ่มต้นเป็น `gemini:gemini-2.5-flash`, `decider = "local"` และ `stt_language = "th"`
   - สามารถสลับไปใช้ `gemini-computer-use:gemini-4-neon` หรือ `gemini-live:gemini-live-1` ได้โดยแก้ใน `%USERPROFILE%\.config\freefall\config.toml`

5. **สคริปต์ติดตั้งและตั้งค่าง่ายๆ**
   - เพิ่ม [`packaging/setup-windows.ps1`](packaging/setup-windows.ps1) สำหรับสร้างไฟล์ config (ไม่ทับของเดิม), ตรวจสอบ `GEMINI_API_KEY`, ตรวจ Python และสร้างทางลัดบน Desktop

---

## วิธีเริ่มต้นใช้งานบน Windows

```powershell
# 1. ตั้งค่า Gemini API Key (ครั้งเดียว แล้วเปิด Terminal ใหม่)
setx GEMINI_API_KEY "YOUR_API_KEY"

# 2. ตั้งค่า config และสร้างทางลัดบน Desktop
powershell -ExecutionPolicy Bypass -File .\clients\windows\packaging\setup-windows.ps1 -CreateShortcut

# 3. เปิดหน้าต่าง System Tray GUI
.\clients\windows\packaging\freefall-gui.cmd
```

## ตัวอย่างการรันจาก CLI

```powershell
# โหมดปลอดภัย (dry-run, ค่าเริ่มต้น)
freefall-windows.exe --text "เปิด notepad แล้วพิมพ์ สวัสดีครับ"

# โหมด Background (เฉพาะแอปที่ระบุ)
freefall-windows.exe --mode background --private notepad --text "พิมพ์ สวัสดีครับ"

# โหมด Drive (ควบคุมเมาส์/คีย์บอร์ดจริง + หน้าต่างยืนยันบน Windows)
freefall-windows.exe --mode drive --accept-drive --text "กดปุ่ม Save"
```

## ข้อควรทราบ
- **หน้าต่างที่รันแบบ Administrator (UIPI):** Windows จะไม่ส่งปุ่ม Esc สองครั้งให้โปรแกรมที่ไม่ได้รันสิทธิ์ Admin หากหน้าต่าง Admin กำลังโฟกัสอยู่
- **Windows Terminal:** `--private WindowsTerminal` ถูกปฏิเสธเพื่อป้องกันการพิมพ์ผิดแท็บ ให้เปิด `conhost.exe powershell` แทน
