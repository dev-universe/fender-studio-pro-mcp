# 2026년 12월 15일 플러그인 검증 인수인계

## 재개 후 Scope 신호와 오디오 스레드 대조

- R615에서 Main 뮤트와 볼륨 0을 독립 확인한 보호곡을 재생했다. Tone Generator가 꺼져 있을 때 Scope 파형은 평평했고, 440 Hz에서 약 7주기, 880 Hz에서 약 14주기가 나타났다. Main Right 비교 채널은 평평했다. 기존 두 후보 컨텍스트는 13회 읽기에서 락이 있었으며 참가자가 0개이고 게시 그래프 슬롯이 비어 있었다. 102요청·55.176초, 앱 91.934초. 준비 중 브리지 응답 기한과 제조사 카탈로그의 중괄호 포함 Class ID 문제를 각각 복구했다.
- R616의 발진기 꺼짐·440 Hz 대조에서 실제 Studio Pro PID를 OS 표본 추출기로 채취했다. `AudioMixThread`에서 `AudioParallelProcessor`의 처리 인터페이스와 CCL 워커를 거쳐 정확한 `studioeffects`의 Scope 캡처 루틴에 도달한 스택을 확인했다. 설치 이미지 UUID와 Scope 바이너리 바이트를 맞추고 REA/Ghidra·LLVM·Craft Anything 범위 10개로 대조했다. 79요청·50.427초, 앱 72.267초.
- R617에서 동일한 Scope의 작성 그래프 태스크에서 부모 `AudioParallelProcessor`를 조회했다. 스택에서 샘플링한 메서드, 스케줄러, 상속 락과 2·3·1개가 들어 있는 세 목록을 11회 관찰했다. 원래 태스크·효과·`AudioFXMusicUnit`과 일치하는 직접 항목은 없었다. 다음은 스케줄러의 중첩 처리 대상을 따라 실제 Scope 인스턴스와 락을 묶는 것이다. 79요청·40.174초, 앱 71.762초. 세 완료 시험은 정확한 Send와 DSP 31행, 두 곡의 해시를 대조했고 정상 설치 18개와 바뀐 설정 9개를 복원했다. [Scope #368](https://github.com/dev-universe/fender-studio-pro-mcp/pull/368)
- R618은 발진기 꺼짐·440 Hz를 대조하는 동안 같은 Scope의 작성 그래프 실행기에서 메서드 `0xc842e0`을 11회 확인했다. 파형은 각각 평평한 선과 주기 신호였다. 79요청·39.363초, 앱 69.045초. R619는 그 실행기가 메서드 `0xcc5be0`의 하위 처리로 들어가는 것을 확인했다. 화면 확인 기한이 초과되어 440 Hz 단계는 진행하지 않았다. 보호곡과 원본 해시를 대조하고 정상 관리 설치 18개와 바뀐 설정 6개를 복원했다. 앱은 93.013초 뒤 종료됐다. `0xcc5be0`이 첫 번째 자식의 처리 메서드를 호출하는 경로를 LLVM과 Craft Anything으로 대조했다. 정확한 파형 기록 객체, 락 소유권과 캡처 세대는 계속 확인한다.
- R620은 발진기 꺼짐에서 평평한 선, 440 Hz에서 주기 파형을 다시 확인했다. 같은 Scope와 Send에서 `0xc842e0 → 0xcc5be0 → 0xbeea04 → 0xba1350`을 11회 관찰했다. 중간의 `0xbeea04`는 실제 오디오 스레드를 샘플링한 R616에도 있었다. `0xba1350`이 첫 번째 하위 처리기로 이어지는 부분을 LLVM과 Craft Anything으로 확인했다. 79요청·23.190초, 앱 114.110초. DSP 31행과 두 곡의 해시가 일치했고 정상 설치 18개와 바뀐 설정 9개를 복원했다.
- R621과 R622에서 샘플과 공유하는 두 번째 래퍼 `0xbdb1dc`를 확인했다. 첫 하위 분기는 `0xcc676c`와 `0xcbb020`으로 이어졌다. 두 시험은 각각 79요청·24.533초와 79요청·31.635초였고 앱은 58.062초와 62.460초에 정상 종료됐다. 두 곡의 해시와 설치 18개·바뀐 설정 9개를 각각 확인했다.
- R623은 R616의 복귀 주소 직전 호출을 역추적했다. 같은 래퍼의 가상 슬롯 `+0x1e0`에서 샘플링한 메서드 `0xbd9fd4`로 들어가며, 수신 효과 포인터가 MCP에서 찾은 정확한 Scope와 일치함을 11회 확인했다. 이후 호출 전후의 선택적 보호 객체에서 비어 있지 않은 값을 관찰하지 못했다. 상위 처리기의 상속 락은 계속 있었고 실제 기록을 보호하는 범위와 캡처 수명은 추가 확인이 필요하다. 79요청·30.651초, 앱 57.151초. DSP 31행과 두 곡 해시가 일치했고 정상 설치 18개와 설정 9개를 복원했다. [Scope #369](https://github.com/dev-universe/fender-studio-pro-mcp/pull/369)
- [Scope #364](https://github.com/dev-universe/fender-studio-pro-mcp/pull/364)는 정확한 헤드 `7c4e0e11`에서 필수 검사 두 개를 통과해 `f0ddef1a`로 병합했다. 원격 브랜치·해시·검증 패키지를 확인한 뒤 완료 워크트리를 닫았다. 동일 볼륨에서 7,608 KiB가 늘었다.
- [Scope #368](https://github.com/dev-universe/fender-studio-pro-mcp/pull/368)은 정확한 헤드 `e3ab7a98`에서 필수 검사 두 개를 통과해 `e32e5f7c`로 병합했다. 원격 브랜치를 유지하고 시험 로그와 빌드를 보존했다. 완료 워크트리를 닫아 동일 볼륨에서 12,088 KiB가 늘었다.
- 고정 내장 대기열 11건과 활성화 후 Serum 검증 2건은 계속 남아 있다. 하드웨어 의존 4건에 쓰는 Volt 276과 Keystation88 MK3는 재개 시 감지되지 않았다. 지금 설치된 Serum은 임시 서명이 확인됐고 Xfer가 문서화한 위치에는 활성화 파일이 없었다. 검증한 정식 활성화 환경에서 두 곡의 저장·재열기를 진행한다.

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
- [Serum #367](https://github.com/dev-universe/fender-studio-pro-mcp/pull/367)의 `770a9e04` 헤드는 코어를 통과했다. GitHub는 macOS arm64 호스팅 러너를 배정하지 못해 해당 잡을 취소했다. Scope #368이 병합된 `main`을 반영해 헤드 `7d541dce`로 검사한다. #362는 별도 작업이다. [이전 macOS 검사](https://github.com/dev-universe/fender-studio-pro-mcp/actions/runs/49327677001/job/151787902748) · [새 헤드 검사](https://github.com/dev-universe/fender-studio-pro-mcp/actions/runs/49333427864)

## 설치와 정리

비공개 Scope 진단 근거와 최근 처리기 워크트리는 후속 소속 확인용으로 보존했다. R619의 네이티브 빌드와 기호는 다음 시험 빌드 전에 별도로 보관했다. 운영 적용 전에 정식 버전과 앱 상태를 다시 확인한다.

병합한 FabFilter 워크트리 세 개에서 원격 브랜치와 정확한 병합을 확인하고 검사 자료·검증 빌드를 별도 로컬 저장소에 남겼다. 정리한 FabFilter 공간은 299,400 KiB와 24,192 KiB였다. #364 워크트리를 유지하고 로컬 릴리스 빌드 및 검증 로그를 보존한 후, 재생성 가능한 두 Cargo 빌드 디렉터리만 치워 1,591,420 KiB를 추가 확보했다. 모든 측정은 동일 APFS 볼륨에서 각 정리 직전·직후에 했다. 사용자 곡, 오디오, 상태 원본과 실험 로그는 로컬 증거로 보존한다.
