# Tech Radar Agent Roadmap

이 프로젝트는 Vector Search Engine의 기본 Rust 단계가 완료된 뒤 시작한다.

## 1단계: URL 조사 CLI

- [ ] Cargo binary 프로젝트 생성
- [ ] `research <URL>` CLI 입력 처리
- [ ] URL 형식 검증
- [ ] HTTP 요청과 timeout 처리
- [ ] 정적 HTML에서 제목과 본문 추출
- [ ] 구조화된 JSON 출력
- [ ] 정상·잘못된 URL 테스트

## 2단계: 저장과 중복 제거

- [ ] SQLite schema 정의
- [ ] 기사 metadata 저장
- [ ] canonical URL 정규화
- [ ] content hash 기반 중복 제거
- [ ] 실행 이력과 오류 저장

## 3단계: 주장과 원출처

- [ ] 기술 주장과 고유명사 추출
- [ ] 검색 질의 생성
- [ ] 논문·공식 문서·GitHub 후보 수집
- [ ] 출처 유형과 신뢰도 분류
- [ ] Apple HALO 기사에서 논문과 공식 저장소 탐색

## 4단계: 검증 보고서

- [ ] 주장과 근거 연결
- [ ] `verified`, `reported`, `inference`, `unknown` 구분
- [ ] Markdown 기술 브리핑 생성
- [ ] 수치에 실험 조건과 근거 링크 포함
- [ ] HALO 예시 보고서 인수 테스트 통과

## 5단계: 자동 수집과 운영 품질

- [ ] RSS 및 공개 API 수집
- [ ] 관심도 점수와 우선순위
- [ ] 일간 digest 생성
- [ ] retry, rate limit, timeout 적용
- [ ] 실행 비용과 model/prompt version 기록
- [ ] 일부 출처 실패 시 부분 결과 보존

## 6단계: Vector Search Engine 연결

- [ ] 기사 embedding 생성 경계 정의
- [ ] Vector Search Engine에 embedding 저장
- [ ] 질문과 관련된 기사 Top-K 검색
- [ ] 검색 결과를 근거 조사에 활용
- [ ] end-to-end 통합 테스트
