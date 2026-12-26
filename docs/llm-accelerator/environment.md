# 실행 환경과 버전 관리

**계획 수립 단계 (GPU 실행 전)**

첫 5회는 맥에서 Rust로 숫자를 계산한다. A100은 [로드맵](roadmap.md)의 6회차부터 필요하다.

## 맥에서 첫 실습 시작하기

저장소 루트 `rust-ai-system-lab/`에서 같은 이름의 폴더가 없을 때 한 번만 실행한다. 프로젝트 생성은 학습자가 직접 한다.

```bash
cargo new --bin --vcs none llm-accelerator
```

`cargo new`는 새 Rust 프로젝트를 만든다. `--bin`은 터미널에서 실행할 프로그램을 선택하고, `--vcs none`은 별도의 Git 저장소 생성을 건너뛴다.
마지막 인자가 폴더와 패키지 이름이다. 생성 메시지와 함께 `llm-accelerator/Cargo.toml`, `llm-accelerator/src/main.rs`가 생기면 준비가 끝난다.
이미 폴더가 있으면 기존 파일부터 확인한다.

생성한 프로젝트가 실행되는지 같은 저장소 루트에서 확인한다.

```bash
cargo run --manifest-path llm-accelerator/Cargo.toml
```

`run`은 프로그램을 컴파일하고 실행한다. `--manifest-path` 뒤에 프로젝트 설정 파일 경로를 명시해 기존 벡터 검색 실습과 구분한다.
처음에는 `Hello, world!`가 나온다. [연구 노트](research/README.md)의 숫자로 `llm-accelerator/src/main.rs`에서 가중치 크기를 계산한 뒤 같은 명령으로 [1회차 완료 조건](roadmap.md)을 확인한다.
모델 파일, CUDA, 외부 Rust 라이브러리는 여기서 필요 없다.

## 단일 GPU 기준 환경

| 항목 | 목표 설정 | 실제로 남길 정보 |
|---|---|---|
| 인프라 | Elice 또는 RunPod 중 한 곳의 Linux 인스턴스 | 제공자, 인스턴스 종류, 단가와 사용 시간 |
| GPU | NVIDIA A100 80GB 한 장 | 정확한 모델명, PCIe 또는 SXM, 노출 메모리와 장치 수, MIG 분할 여부 |
| 소프트웨어 | vLLM 0.35.0, CUDA 13.0 기준 | 이미지 태그와 가능하면 digest, 드라이버, PyTorch와 CUDA 런타임, vLLM 버전 |
| 모델 | `Qwen/Qwen3-8B` (모델 클래스 `Qwen3ForCausalLM`) | 아래 모델과 토크나이저의 리비전 |
| 정밀도 | BF16 가중치, 양자화 없음, KV 캐시 자료형 `auto` | 실제 KV 자료형이 BF16인지와 선택된 Attention 백엔드 |
| 서버 | 모델 최대 길이 16,384토큰, GPU 한 장, prefix caching 끔 | 실제 실행 인자, 캐시 크기와 시작 로그의 메모리 내역 |

모델과 토크나이저 리비전은 [Qwen3-8B 공개 스냅샷](https://huggingface.co/Qwen/Qwen3-8B/tree/b968826d9c46dd6066d109eabc6255188de91218)의
`b968826d9c46dd6066d109eabc6255188de91218`로 맞춘다. 서버에서 `--revision`과 `--tokenizer-revision`에 같은 값을 지정한다.
최대 길이는 입력과 출력을 합친 한도다. 가장 긴 요청도 8,192 + 128 = 8,320토큰이 들어간다.

## 인스턴스에서 확인할 차이

- [vLLM 0.35.0 지원 모델](https://docs.vllm.ai/en/v0.35.0/models/supported_models/)에서 이 아키텍처를 확인했다. 실제 인스턴스에서는 시작 로그와 첫 응답으로 동작을 검증한다.
- [GPU 설치 문서](https://docs.vllm.ai/en/v0.35.0/getting_started/installation/gpu/)에 따라 CUDA 13.0 기본 배포판에 맞는 환경을 고른다. 일반 실행은 R580 이상 드라이버를 기준으로 삼는다. `nvidia-smi`에 표시되는 CUDA 지원 버전과 PyTorch가 쓰는 CUDA 버전을 각각 기록한다.
- [서버 옵션](https://docs.vllm.ai/en/v0.35.0/cli/serve/)에서 `--max-model-len`은 전체 길이, `--disable-prefix-caching`은 요청 간에 동일한 입력 앞부분을 재사용하는 기능을 끄는 설정이다. 한 요청 안에서 사용하는 KV 캐시는 유지된다.
- 제공자나 GPU, 모델, 엔진 버전이 달라지면 변경점을 밝히고 실험을 구분한다. 서로 다른 환경에서 얻은 수치로 하나의 입력 길이 비교표를 채우지 않는다.

GPU를 빌리기 전에 단가와 예상 사용 시간을 확인한다. 공개 모델과 합성 입력만 사용하고, 실행 후 결과를 보존한 뒤 과금 자원 상태를 확인한다. 토큰, 접속 주소, 인증정보와 가중치 파일은 저장소에 남기지 않는다.

[첫 실험 계획](experiments/01-input-length.md), [설계](design.md)
