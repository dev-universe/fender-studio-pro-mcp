# 2026년 12월 15일 플러그인 검증 인수인계

## 마지막 검증과 다음 작업

- Serum 2와 Serum 2 FX의 활성화된 VST3 `.song` 저장·재열기 두 건이 남았다. 이번 Mac에서 공식 활성화는 확인되지 않았다. Xfer 서명 2.1.5 데모로 확인한 R551과 R552의 제한은 그대로 적용된다. 활성화가 확인되면 실제 Studio Pro 8.1.1 빌드 113103에서 제품별로 별도 시험곡을 만들고 같은 인스턴스, 초기 개시 시점 또는 렌더 지문, 설정 저장과 새 프로세스 복원을 비교한다. 원래 설치와 사용자 곡을 보존한다. [R551](https://github.com/dev-universe/fender-studio-pro-mcp/blob/main/docs/evidence/2026-11-26-serum2-demo-delay-reopen.md) · [R552](https://github.com/dev-universe/fender-studio-pro-mcp/blob/main/docs/evidence/2026-11-26-serum2-fx-demo-delay-recovery.md)
- Scope는 R605에서 MCP 엔진값 48,000 Hz를 세 번 읽어 화면의 48.0 kHz 및 512샘플 버퍼와 대조했다. R606에서는 동일하게 재개한 Send의 그래프 소유 객체를 두 번 확인했다. R608~R610은 REA/Ghidra 함수 7개와 Craft Anything 바이트 범위 4개를 대조하고 실앱에서 같은 객체의 AudioTaskProcessor 및 상위 객체를 확인했다. 상위에서 상속된 락은 두 독립 읽기에서 후보 엔진 컨텍스트 두 곳의 락과 모두 달랐다. 실제 파형을 기록하는 처리기의 그래프 소속과 락 범위, 현재 캡처 세대를 확인한 뒤 파형 읽기를 검토한다. 임시 진단본은 비공개로 유지했다. [Scope #364](https://github.com/dev-universe/fender-studio-pro-mcp/pull/364)
- R611은 별도 후보가 `AudioSynthSlot` 및 `AudioSynthFolder` 경유 경로임을 대조했다. R612와 R614에서 현재 Scope 효과에 붙은 `AudioFXMusicUnit`을 독립적으로 확인했다. R613은 재생 중 공개 Send 조회가 정지 조건에 따라 거부됐고, Stop을 확인한 뒤 보호된 앱과 설치를 복구했다. R614는 일반 플러그인 조회로 실제 재생 위치가 전진하는 동안 같은 Scope를 두 번 확인했다. 재생 전과 재생 중 관찰한 두 엔진 컨텍스트의 참가 목록은 비어 있었다. 다음은 정확한 효과의 오디오 처리 유닛에서 시작해 통제된 신호로 실제 처리 참가자와 게시 경계를 확인하는 것이다.
- 내장 플러그인 고정 잔여는 Scope 포함 11건이다. 이 중 소프트웨어 7건, 장비 의존 4건이다. 마지막 확인에서 Volt 276과 Keystation88 MK3는 감지되지 않았다. 장비 대기를 제외한 소프트웨어는 3~7작업일, 활성화 확인 후 Serum은 별도 3~6시간 예상이다. 지정된 세션 종료 시각은 없다. [직전 대기열과 검증](LOOP_HANDOFF_2026-11-25_AFTERNOON.md#2026-11-27-9시-24분-scope-캡슐-응답-병합)

## Ableton Serum 진단 재사용

[Ableton #8](https://github.com/dev-universe/ableton-mcp/pull/8)은 Live 12.4.15에서 Serum 2와 FX를 VST3·AU로 각각 새로 넣어 프리셋 왕복과 오디오 일치를 확인했다. [Ableton #12](https://github.com/dev-universe/ableton-mcp/pull/12)는 공장 프리셋 626개 조회 및 대표 프리셋을 수정한 뒤 새로 불러오는 경로까지 확인했다. 당시 환경과 현재 시스템 VST3의 arm64·x86_64 슬라이스 지문이 일치한다. 공식 서명 데모는 별도 바이너리이고, 당시 작업에서 `.als` 전체를 닫고 재열어 비교했다는 근거는 발견하지 못했다.

R607은 당시 Live에서 직접 저장한 두 VST3 프리셋의 원래 `Comp`를 Xfer 서명 데모에 SDK 호스트로 적용했다. 각 입력에서 96,000 스테레오 프레임을 렌더링했다. 데모가 저장한 352바이트·356바이트 상태를 새 프로세스에 적용하면 두 소리가 달라졌다. 원본을 다시 적용하면 각각 오디오가 정확히 복원됐다. 여섯 독립 프로세스로 다시 확인하는 데 0.77초가 걸렸다. 이 실험은 원본 프리셋 보존과 재적용의 근거로 사용한다. [Serum #367](https://github.com/dev-universe/fender-studio-pro-mcp/pull/367)

## FabFilter 및 공개 PR

- [#363](https://github.com/dev-universe/fender-studio-pro-mcp/pull/363) `635a4dcf`. R599 정지·뮤트 재생 구간에서 대상 7종은 0, 지속 비교용 Pro-R은 0.035를 유지했다. 190요청·32.692초, 전체 파라미터 1,584행과 지문 8개 원복.
- [#365](https://github.com/dev-universe/fender-studio-pro-mcp/pull/365) `09662f4c`. R601 소유 진단 VST3에서 양수 0.625는 그대로 컨트롤러로 전달되고, 음수 관찰값에서 독립 컨트롤러 읽기는 0이었다. 35요청·35.432초.
- [#366](https://github.com/dev-universe/fender-studio-pro-mcp/pull/366) `326a3f2d`. R602 SDK 통제 비교, R603 7종 실유효 신호에서 Pro-G 약 0.278과 나머지 6종 0, R604 소유곡 한 번 저장 및 새 프로세스에서 Pro-G 0을 확인했다. R603 179요청·41.812초, R604 69요청·80.020초. 측정한 두 구간과 저장 결과의 검증은 완료했다. 실제 제조사 구현의 정확한 호스트 콜백은 관찰하지 않았다.
- Scope #364의 현재 헤드 `7c4e0e11`과 Serum #367의 `e913fe69`는 코어 검사를 통과했다. GitHub는 macOS arm64 호스팅 러너를 배정하지 못해 두 PR 모두 최초 검사와 재시도를 취소했다. #364의 제품 소스에서 로컬 macOS arm64 코어 290개, 네이티브 843개 및 릴리스 패키지 생성을 확인했다. 러너 배정이 복구되면 최신 `main`을 포함하는 정확한 헤드에서 GitHub 필수 검사 두 개를 통과시킨 뒤 한 건씩 병합한다. #362는 별도 작업이다. [Scope macOS 검사](https://github.com/dev-universe/fender-studio-pro-mcp/actions/runs/49317087978/job/151749948861) · [Serum macOS 검사](https://github.com/dev-universe/fender-studio-pro-mcp/actions/runs/49314110520/job/151751316465)

## 설치와 정리

마지막 실앱 R614는 21요청·3.101초, 앱 22.967초로 정상 종료했다. Scope DSP 31행, 같은 Send·Scope 식별자, 정지 상태와 시험곡 바이트를 대조했다. 정상 관리 설치 18개와 바뀐 설정 8개를 원복했다. 비공개 Scope 진단 근거와 최근 처리기 워크트리는 후속 소속 확인용으로 보존했다. 운영 적용 전에 정식 버전과 앱 상태를 다시 확인한다.

병합한 FabFilter 워크트리 세 개에서 원격 브랜치와 정확한 병합을 확인하고 검사 자료·검증 빌드를 별도 로컬 저장소에 남겼다. 정리한 FabFilter 공간은 299,400 KiB와 24,192 KiB였다. #364 워크트리를 유지하고 로컬 릴리스 빌드 및 검증 로그를 보존한 후, 재생성 가능한 두 Cargo 빌드 디렉터리만 치워 1,591,420 KiB를 추가 확보했다. 모든 측정은 동일 APFS 볼륨에서 각 정리 직전·직후에 했다. 사용자 곡, 오디오, 상태 원본과 실험 로그는 로컬 증거로 보존한다.
