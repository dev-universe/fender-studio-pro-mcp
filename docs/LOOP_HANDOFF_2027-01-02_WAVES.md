# Waves 즐겨찾기와 MCP 도구 프로필

다음 플러그인 작업은 사진으로 지정한 Waves VST3 84개다. 이전 Ampire, FabFilter와 Serum 대기열은 [직전 인수인계](LOOP_HANDOFF_2026-12-15_PLUGIN_RESUME.md)에 있다. 사진에 있는 83개 Stereo와 PuigChild 660 Mono의 클래스 ID를 각각 검증한다. Waves P0의 실제 호스트 검증 잔여량은 84개다.

## 다음 작업

1. 로컬 Waves 우선순위 CSV와 Studio Pro의 새 카탈로그를 대조한다. WaveShell1-VST3 17.1에서 사진 84개를 발견했다. ARM64 후보 번들은 76개이며 나머지 스캔 후보는 652개 클래스다. 로컬 셸과 후보들의 ad hoc 서명은 제작사 Team ID를 제공하지 않았다. Waves Central 공식 설치 근거와 실제 라이선스 상태를 먼저 확인한다.
2. 보호한 시험곡에서 CLA-76 Stereo로 문서, 클래스 ID, 인스턴스, DSP와 컨트롤러 페이지 바인딩을 확인한다. 다음은 F6와 F6-RTA, PuigChild 660 Mono와 670 Stereo, WLM Meter다. 각 판정은 실제 변경, 독립 조회, 원복, 재개 근거와 오디오 관측을 분리한다. 검증된 기능은 지원 표와 양쪽 README에 함께 반영한다.
3. REA 7.2.0의 Mach-O 조회, Craft-Anything CLI 0.8.0 Deep 조사와 Ghidra 12.2의 ARM64 불러오기를 76개 후보에 적용했다. CLI와 분석 환경은 로컬에 설치했다. REA의 새 프로세스는 JDK 25와 Ghidra 12.2를 사용한다. 증거는 로컬 waves-p0와 waves-updates 폴더에 있다. 제조사 원본과 사용자 이미지는 로컬에 보존한다.

## MCP 프로필

[PR #377](https://github.com/dev-universe/fender-studio-pro-mcp/pull/377)의 `3b612d5d`는 서버가 시작될 때 도구 정의를 만들고 목록과 호출에 같은 집합을 쓴다. 실제 stdio로 full 75개 35,623토큰, named 73개 21,455토큰, plugin-inspect 6개 2,027토큰을 측정했다. 기준은 압축 JSON에 적용한 o200k_base다. 로컬 Rust 298개, JS 474개, Python 560개가 통과했다. 직접 호출 차단과 설정 우선순위도 별도 확인했다. 검사 결과와 정리 상태는 아래 마감 기록을 우선한다.

기본 full을 유지한다. 일반 편집은 `serve --tool-profile named`, 제한된 조회는 `serve --tool-profile plugin-inspect`를 선택할 수 있다. 측정치와 다음 Rust 검색·요약 계획은 로컬 MCP_TOKENS.ko.md에 있다.

## 마감 기록

- [#378 검사](https://github.com/dev-universe/fender-studio-pro-mcp/actions/runs/53177767353)와 [#377 검사](https://github.com/dev-universe/fender-studio-pro-mcp/actions/runs/53179717984)는 각각 Linux 범위 판정, Core와 macOS arm64를 통과했다. 순서대로 main에 098116c1, 654a2601로 병합했다. 열린 PR은 0개다.
- #378은 Ubuntu에서 변경 범위를 판단한다. 기반 이력이 불분명하면 Mac 검사를 실행한다. 최근 PR 30건의 병합 차이를 재현했을 때 20건이 생략 가능했다. #377 PR은 기반 변경으로 전체 검사를 거쳤다.
- 후보 76개 모두 _WP_ 진입점이 있었고 VST3 GetPluginFactory는 WaveShell에서 확인했다. 같은 번들을 공유하는 변형의 클래스 ID를 보존한다.
- 두 단위의 워크트리를 제거해 3,040,168 KiB를 회수했다. 원격 브랜치와 로컬 waves-p0에 검증 기록, 우선순위 CSV, 시험 빌드를 보존했다.
- [병합 후 main 검사](https://github.com/dev-universe/fender-studio-pro-mcp/actions/runs/53180857810)에서 범위 판정이 8초 만에 끝났고 Mac 작업은 러너 배정 없이 생략됐다. Core는 5분 8초에 성공했다.
