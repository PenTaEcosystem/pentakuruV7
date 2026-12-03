; Build with Inno Setup 6.7.3+; no account credentials are embedded.
#define Root AddBackslash(SourcePath) + ".."
#include Root + "\dist\prerequisites\vc-runtime-version.iss"
#include Root + "\dist\prerequisites\office-runtime-version.iss"
#include Root + "\dist\prerequisites\webview-runtime-version.iss"
#ifdef PentaKuruTest
  #ifndef PentaKuruRealRuntimeCheck
    #define PentaKuruRuntimeSimulation
  #endif
  #define InstallerId "{{E85C7981-7822-482D-AD2A-C87F86B657CA}"
  #define InstallerOutput Root + "\.build\installer-test"
  #ifdef PentaKuruRealRuntimeCheck
    #define InstallerName "PentaKuru-Setup-Test-RealRuntime"
  #else
    #define InstallerName "PentaKuru-Setup-Test"
  #endif
#else
  #define InstallerId "{{4C845C79-7719-495E-A2E2-67DD1A9A8E49}"
  #define InstallerOutput Root + "\dist"
  #define InstallerName "PentaKuru-Setup"
#endif
[Setup]
AppId={#InstallerId}
AppName=PentaKuru
AppVersion=0.2.4
AppPublisher=Pentasys
DefaultDirName={localappdata}\Programs\PentaKuru
DefaultGroupName=PentaKuru
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
WizardStyle=modern dark includetitlebar
WizardSizePercent=115
DisableWelcomePage=no
DisableDirPage=no
DisableProgramGroupPage=yes
UsePreviousAppDir=yes
UsePreviousSetupType=yes
CloseApplications=yes
RestartApplications=no
UninstallDisplayIcon={app}\PentaKuru.exe
SetupIconFile={#Root}\assets\pentakuru-icon.ico
WizardImageFile={#Root}\assets\pentakuru-wizard.bmp
WizardSmallImageFile={#Root}\assets\pentakuru-wizard-small.bmp
#ifdef PentaKuruTest
Compression=none
SolidCompression=no
#else
Compression=lzma2
SolidCompression=yes
#endif
OutputDir={#InstallerOutput}
OutputBaseFilename={#InstallerName}
LicenseFile={#Root}\LICENSE

[Languages]
Name: "vi"; MessagesFile: "compiler:Default.isl"

[Messages]
ClickNext=Bấm Tiếp tục để tiếp tục hoặc Hủy để thoát bộ cài.
ButtonWizardBrowse=Duyệt...
ButtonNewFolder=Tạo thư mục
ButtonYes=Có
ButtonNo=Không
ExitSetupTitle=Thoát bộ cài
ExitSetupMessage=Cài đặt chưa hoàn tất. Anh có muốn thoát và cài lại sau không?
SetupWindowTitle=Cài đặt PentaKuru
WelcomeLabel1=Chào mừng đến với PentaKuru
WelcomeLabel2=Bộ cài sẽ hướng dẫn anh chọn nơi cài và những tiện ích cần sử dụng.%n%nCó thể thay đổi tiện ích sau trong Settings. LibreOffice đi kèm bộ cài và chỉ cài khi chọn Office; Music và Clip cần kết nối Internet.%n%nBấm Tiếp tục để bắt đầu.
ButtonBack=< Quay lại
ButtonNext=Tiếp tục >
ButtonInstall=Cài đặt
ButtonCancel=Hủy
ButtonFinish=Hoàn tất
ButtonBrowse=Duyệt...
WizardLicense=Điều khoản sử dụng
LicenseLabel=Vui lòng đọc giấy phép trước khi tiếp tục.
LicenseAccepted=Tôi đồng ý với điều khoản
LicenseNotAccepted=Tôi không đồng ý
WizardSelectDir=Chọn nơi cài đặt
SelectDirDesc=PentaKuru sẽ được cài vào thư mục nào?
SelectDirLabel3=Bấm Tiếp tục để dùng thư mục này hoặc Duyệt để chọn thư mục khác.
WizardSelectComponents=Chọn tiện ích
SelectComponentsDesc=Chọn những tiện ích anh muốn sử dụng.
SelectComponentsLabel2=Bỏ chọn những tiện ích chưa cần. Office cài LibreOffice đi kèm, không cần tải mạng; bỏ chọn thì bỏ qua. Kanban trong Notes lưu trên máy, không cần máy chủ.
WizardSelectTasks=Tùy chọn bổ sung
SelectTasksDesc=Chọn biểu tượng truy cập nhanh.
SelectTasksLabel2=Chọn những tùy chọn anh muốn tạo, sau đó bấm Tiếp tục.
WizardReady=Sẵn sàng cài đặt
ReadyLabel1=Kiểm tra lựa chọn trước khi cài PentaKuru.
ReadyLabel2b=Bấm Cài đặt để tiếp tục hoặc Quay lại để đổi lựa chọn.
ReadyMemoDir=Thư mục cài đặt:
ReadyMemoType=Kiểu cài:
ReadyMemoComponents=Tiện ích:
ReadyMemoTasks=Tùy chọn:
WizardInstalling=Đang cài đặt
InstallingLabel=Đang giải nén PentaKuru và ghi lựa chọn tiện ích. Vui lòng chờ.
FinishedHeadingLabel=Cài đặt PentaKuru hoàn tất
FinishedLabel=PentaKuru đã được cài trên máy. Mở Settings để cấu hình API AI và đăng nhập Music/Clip. Những tiện ích chưa chọn có thể bật sau.

[Types]
Name: "standard"; Description: "Cơ bản — ghi chú, tìm file, chính tả, Sally"
Name: "minimal"; Description: "Tối giản — PentaKuru và AI"
Name: "custom"; Description: "Tự chọn tiện ích"; Flags: iscustom

[Components]
Name: "core"; Description: "PentaKuru và AI (bắt buộc)"; Types: standard minimal custom; Flags: fixed
Name: "notes"; Description: "Ghi chú"; Types: standard
Name: "search"; Description: "Tìm file"; Types: standard
Name: "spell"; Description: "Sửa chính tả"; Types: standard
Name: "sally"; Description: "Sally — phiên dịch"; Types: standard
Name: "office"; Description: "Office — LibreOffice"; Types: standard custom; Flags: disablenouninstallwarning
Name: "office\writer"; Description: "Writer — tài liệu Word, AI chỉnh sửa"; Types: standard custom; Flags: disablenouninstallwarning
Name: "office\impress"; Description: "Impress — PowerPoint, AI chỉnh sửa"; Types: standard custom; Flags: disablenouninstallwarning
Name: "office\calc"; Description: "Calc — mở bảng tính Excel"; Types: standard custom; Flags: disablenouninstallwarning
Name: "music"; Description: "Penta Music — nhạc, playlist và tìm kiếm"; Flags: disablenouninstallwarning
Name: "clip"; Description: "Penta Clip — video"; Flags: disablenouninstallwarning

[Tasks]
Name: "desktopicon"; Description: "Tạo biểu tượng trên Desktop"; Flags: unchecked

[Files]
Source: "{#Root}\scripts\install-office.ps1"; Flags: dontcopy
; Already-compressed payloads are stored raw in their own chunks: the build is faster and
; installing PentaKuru no longer decompresses ~600 MB of runtimes it may never use.
Source: "{#Root}\dist\prerequisites\vc_redist.x64.exe"; Flags: dontcopy nocompression
Source: "{#Root}\dist\prerequisites\MicrosoftEdgeWebView2RuntimeInstallerX64.exe"; Flags: dontcopy nocompression
Source: "{#Root}\dist\prerequisites\LibreOffice-26.8.1.msi"; Flags: dontcopy nocompression
Source: "{#Root}\target\release\pentakuru.exe"; DestDir: "{app}"; DestName: "PentaKuru.exe"; Flags: ignoreversion; Components: core
Source: "{#Root}\LICENSE"; DestDir: "{app}"; Components: core
Source: "{#Root}\LICENSE-PENTEYE-MIT"; DestDir: "{app}"; Components: core
Source: "{#Root}\THIRD-PARTY-NOTICES.md"; DestDir: "{app}"; Components: core
Source: "{#Root}\docs\OFFICE-MEDIA-INTEGRATION.md"; DestDir: "{app}\docs"; Components: core
Source: "{#Root}\docs\INSTALLER.md"; DestDir: "{app}\docs"; Components: core
Source: "{#Root}\docs\CONNECTED-WORKSPACE.md"; DestDir: "{app}\docs"; Components: core
Source: "{#Root}\dist\PentaKuru-Watch-1.2.3.zab"; DestDir: "{app}\watch"; Components: core; Flags: skipifsourcedoesntexist

[InstallDelete]
Type: files; Name: "{app}\PentaEye.exe"
Type: files; Name: "{app}\scripts\install-deeptutor.ps1"
Type: files; Name: "{app}\docs\DEEPTUTOR-ONECLICK.md"
Type: filesandordirs; Name: "{app}\prerequisites\DeepTutor"
; Retired tutor runtime beside notes: remove only its known runtime files, keep anything else.
Type: filesandordirs; Name: "{app}\Penteye Notes\DeepTutor\engines"
Type: filesandordirs; Name: "{app}\Penteye Notes\DeepTutor\runtime"
Type: filesandordirs; Name: "{app}\Penteye Notes\DeepTutor\downloads"
Type: files; Name: "{app}\Penteye Notes\DeepTutor\install*"
Type: files; Name: "{app}\Penteye Notes\DeepTutor\runtime-*"
Type: dirifempty; Name: "{app}\Penteye Notes\DeepTutor"
Type: filesandordirs; Name: "{userdocs}\Penteye Notes\DeepTutor\engines"
Type: filesandordirs; Name: "{userdocs}\Penteye Notes\DeepTutor\runtime"
Type: filesandordirs; Name: "{userdocs}\Penteye Notes\DeepTutor\downloads"
Type: files; Name: "{userdocs}\Penteye Notes\DeepTutor\install*"
Type: files; Name: "{userdocs}\Penteye Notes\DeepTutor\runtime-*"
Type: dirifempty; Name: "{userdocs}\Penteye Notes\DeepTutor"

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Penteye"; ValueData: """{app}\PentaKuru.exe"""; Flags: uninsdeletevalue; Check: LegacyAutostartEnabled

; "Open with PentaKuru" for documents: the file opens straight in LibreOffice.
Root: HKCU; Subkey: "Software\Classes\PentaKuru.Document"; ValueType: string; ValueName: ""; ValueData: "Tài liệu · mở bằng PentaKuru (LibreOffice)"; Flags: uninsdeletekey; Components: office
Root: HKCU; Subkey: "Software\Classes\PentaKuru.Document\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\PentaKuru.exe"",0"; Components: office
Root: HKCU; Subkey: "Software\Classes\PentaKuru.Document\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\PentaKuru.exe"" ""%1"""; Components: office
Root: HKCU; Subkey: "Software\Classes\Applications\PentaKuru.exe\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\PentaKuru.exe"" ""%1"""; Flags: uninsdeletekey; Components: office
Root: HKCU; Subkey: "Software\Classes\.doc\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.docx\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.docm\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.dot\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.dotx\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.odt\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.ott\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.rtf\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.txt\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.xls\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.xlsx\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.xlsm\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.csv\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.ods\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.ots\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.ppt\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.pptx\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.pps\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.ppsx\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.odp\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office
Root: HKCU; Subkey: "Software\Classes\.otp\OpenWithProgids"; ValueType: none; ValueName: "PentaKuru.Document"; Flags: uninsdeletevalue; Components: office

[Icons]
Name: "{group}\PentaKuru"; Filename: "{app}\PentaKuru.exe"; WorkingDir: "{app}"
Name: "{group}\Gỡ PentaKuru"; Filename: "{uninstallexe}"
Name: "{autodesktop}\PentaKuru"; Filename: "{app}\PentaKuru.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\PentaKuru.exe"; Description: "Mở PentaKuru ngay"; WorkingDir: "{app}"; Flags: nowait postinstall skipifsilent; Check: VcRuntimeCanLaunch

[UninstallDelete]
Type: files; Name: "{app}\installation-options.json"

[Code]
#include "vc-runtime-check.iss"
#include "webview-runtime-check.iss"
#include "office-runtime-check.iss"
function LegacyAutostartEnabled: Boolean;
begin
#ifdef PentaKuruTest
  Result := False;
#else
  Result := RegValueExists(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'Penteye');
#endif
end;

function SelectedBool(Name: String): String;
begin
  if WizardIsComponentSelected(Name) then Result := 'true' else Result := 'false';
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Plan, PlanPath: String;
begin
  if CurStep = ssPostInstall then begin
    Log('VC_RUNTIME_LAUNCH_READY=' + IntToStr(Ord(VcRuntimeCanLaunch)));
    Plan := '{"schema":1,"installation_id":"' + GetDateTimeString('yyyymmddhhnnsszzz', '-', ':') + '",';
    Plan := Plan + '"notes":' + SelectedBool('notes') + ',"search":' + SelectedBool('search');
    Plan := Plan + ',"spell":' + SelectedBool('spell') + ',"sally":' + SelectedBool('sally');
    Plan := Plan + ',"writer":' + SelectedBool('office\writer');
    Plan := Plan + ',"impress":' + SelectedBool('office\impress') + ',"calc":' + SelectedBool('office\calc');
    Plan := Plan + ',"music":' + SelectedBool('music') + ',"clip":' + SelectedBool('clip');
    Plan := Plan + '}';
    PlanPath := ExpandConstant('{app}\installation-options.json');
    if not SaveStringToFile(PlanPath, Plan, False) then
      RaiseException('Không ghi được lựa chọn tiện ích. Vui lòng cài lại vào thư mục có quyền ghi.');
  end;
end;
