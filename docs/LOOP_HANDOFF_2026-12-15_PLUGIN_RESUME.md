# 2026년 12월 15일 플러그인 검증 인수인계

## 마지막 검증과 다음 작업

- Serum 2와 Serum 2 FX의 활성화된 VST3 `.song` 저장·재열기 두 건이 남았다. 이번 Mac에서 공식 활성화는 확인되지 않았다. Xfer 서명 2.1.5 데모로 확인한 R551과 R552의 제한은 그대로 적용된다. 활성화가 확인되면 실제 Studio Pro 8.1.1 빌드 113103에서 제품별로 별도 시험곡을 만들고 같은 인스턴스, 초기 개시 시점 또는 렌더 지문, 설정 저장과 새 프로세스 복원을 비교한다. 원래 설치와 사용자 곡을 보존한다. [R551](https://github.com/dev-universe/fender-studio-pro-mcp/blob/main/docs/evidence/2026-11-26-serum2-demo-delay-reopen.md) · [R552](https://github.com/dev-universe/fender-studio-pro-mcp/blob/main/docs/evidence/2026-11-26-serum2-fx-demo-delay-recovery.md)
- Scope는 R605에서 MCP 엔진값 48,000 Hz를 세 번 읽어 화면의 48.0 kHz 및 512샘플 버퍼와 대조했다. R606에서는 동일하게 재개한 Send의 그래프 소유 객체를 두 번 확인했다. R608은 REA/Ghidra 함수 7개와 Craft Anything 바이트 범위 4개를 대조하고 실앱에서 같은 소유 객체의 AudioTaskProcessor를 두 번 확인했다. 태스크의 명시적 락은 두 번 모두 비어 있었고 상위 객체 참조는 있었다. 다음은 상위 객체의 정확한 제공 경로와 게시된 그래프 락을 비교하는 것이다. 같은 락의 보호 범위와 현재 캡처 세대까지 확인한 뒤 파형 읽기를 검토한다. 임시 진단본은 비공개로 유지했다. [Scope #364](https://github.com/dev-universe/fender-studio-pro-mcp/pull/364)
- 내장 플러그인 고정 잔여는 Scope 포함 11건이다. 이 중 소프트웨어 7건, 장비 의존 4건이다. 마지막 확인에서 Volt 276과 Keystation88 MK3는 감지되지 않았다. 장비 대기를 제외한 소프트웨어는 3~7작업일, 활성화 확인 후 Serum은 별도 3~6시간 예상이다. 지정된 세션 종료 시각은 없다. [직전 대기열과 검증](LOOP_HANDOFF_2026-11-25_AFTERNOON.md#2026-11-27-9시-24분-scope-캡슐-응답-병합)

## Ableton Serum 진단 재사용

[Ableton #8](https://github.com/dev-universe/ableton-mcp/pull/8)은 Live 12.4.15에서 Serum 2와 FX를 VST3·AU로 각각 새로 넣어 프리셋 왕복과 오디오 일치를 확인했다. [Ableton #12](https://github.com/dev-universe/ableton-mcp/pull/12)는 공장 프리셋 626개 조회 및 대표 프리셋을 수정한 뒤 새로 불러오는 경로까지 확인했다. 당시 환경과 현재 시스템 VST3의 arm64·x86_64 슬라이스 지문이 일치한다. 공식 서명 데모는 별도 바이너리이고, 당시 작업에서 `.als` 전체를 닫고 재열어 비교했다는 근거는 발견하지 못했다.

R607은 당시 Live에서 직접 저장한 두 VST3 프리셋의 원래 `Comp`를 Xfer 서명 데모에 SDK 호스트로 적용했다. 각 입력에서 96,000 스테레오 프레임을 렌더링했다. 데모가 저장한 352바이트·356바이트 상태를 새 프로세스에 적용하면 두 소리가 달라졌다. 원본을 다시 적용하면 각각 오디오가 정확히 복원됐다. 여섯 독립 프로세스로 다시 확인하는 데 0.77초가 걸렸다. 이 실험은 원본 프리셋 보존과 재적용의 근거로 사용한다. [Serum #367](https://github.com/dev-universe/fender-studio-pro-mcp/pull/367)

## FabFilter 및 공개 PR

- [#363](https://github.com/dev-universe/fender-studio-pro-mcp/pull/363) `635a4dcf`. R599 정지·뮤트 재생 구간에서 대상 7종은 0, 지속 비교용 Pro-R은 0.035를 유지했다. 190요청·32.692초, 전체 파라미터 1,584행과 지문 8개 원복.
- [#365](https://github.com/dev-universe/fender-studio-pro-mcp/pull/365) `09662f4c`. R601 소유 진단 VST3에서 양수 0.625는 그대로 컨트롤러로 전달되고, 음수 관찰값에서 독립 컨트롤러 읽기는 0이었다. 35요청·35.432초.
- [#366](https://github.com/dev-universe/fender-studio-pro-mcp/pull/366) `326a3f2d`. R602 SDK 통제 비교, R603 7종 실유효 신호에서 Pro-G 약 0.278과 나머지 6종 0, R604 소유곡 한 번 저장 및 새 프로세스에서 Pro-G 0을 확인했다. R603 179요청·41.812초, R604 69요청·80.020초. 측정한 두 구간과 저장 결과의 검증은 완료했다. 실제 제조사 구현의 정확한 호스트 콜백은 관찰하지 않았다.
- Scope #364와 Serum #367은 독립 증거 단위다. #364부터 최신 `main`을 포함한 정확한 헤드에서 두 필수 검사를 확인한다. #362는 별도 작업이다.

## 설치와 정리

마지막 실앱 R608은 11요청·6.288초, 앱 31.055초로 정상 종료했다. Scope DSP 31행, 같은 Send·Scope 식별자와 시험곡 바이트를 대조했다. 정상 관리 설치 18개와 바뀐 설정 8개를 원복했다. R606 및 R608 비공개 진단 워크트리를 후속 태스크·상위 객체 대조용으로 보존했다. 운영 적용 전에 정식 버전과 앱 상태를 다시 확인한다.

병합한 FabFilter 워크트리 세 개에서 원격 브랜치와 정확한 병합을 확인하고 검사 자료·검증 빌드를 별도 로컬 저장소에 남겼다. 동일 APFS 볼륨에서 각 정리 직전·직후의 증가분은 299,400 KiB와 24,192 KiB였다. 그 외 워크트리는 변경하지 않았다. 사용자 곡, 오디오, 상태 원본, 접속 경로는 로컬 증거로 보존한다.
