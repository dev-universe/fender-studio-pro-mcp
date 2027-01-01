# Waves VST3 사진 84개 실앱 검증

[이전 인수인계](LOOP_HANDOFF_2027-01-02_WAVES.md)의 첫 실앱 과제를 마쳤다. 사용자가 Waves Central 확인을 생략하도록 지정했다. [#379](https://github.com/dev-universe/fender-studio-pro-mcp/pull/379)의 `35af9a76`를 [검사](https://github.com/dev-universe/fender-studio-pro-mcp/actions/runs/53185450165) 후 main `0574ebd8`에 병합했다. 열린 PR은 없다. 완료한 검증 워크트리를 정리했고 같은 볼륨에서 12,505,088바이트를 회수했다. 원격 브랜치와 검증 근거를 보존했다.

- Studio Pro 8.1.1 build 113103 arm64, WaveShell1-VST3 17.1, 제품 17.1.42에서 84개 클래스의 개별 인서트, 전체 DSP 파라미터 조회, 대표값 변경·독립 읽기·원복과 재시작을 확인했다. 초기 6개와 최종 84개 시험곡을 각각 앱 종료 후 다시 열었다. 저장 파일의 84개 VST3 클래스 ID도 모두 대조했다.
- 14,351개 중 14,082개는 내부 값이 동일했고 268개는 표시값만 일치했다. CLA MixHub의 Change Notify Insert는 -3.0에서 0.0으로 달라졌다. Pre:On/Off를 별도 복원하고 필터와 스위치까지 확인했다. VU Meter는 Bypass만 시험했다.
- 시험용 호스트를 종료했다. 기준 시험곡과 데이터는 로컬 waves-p0/live01에 보존했다. 새 REA 7.2.0과 Ghidra 12.2로 셸과 첫 네 번들을 다시 대조했다. 76개 기존 후보의 SHA-256이 모두 일치했다. Craft-Anything도 셸을 조사했다.
- 다음은 CLA MixHub 무편집 대조군과 편집 후 복원한 인스턴스를 두고 재열기 차이를 구분하는 일이다. 84개의 모든 쓰기와 실제 신호 응답, 다른 652개 후보는 별도 범위다.
