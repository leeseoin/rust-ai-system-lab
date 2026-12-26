# 벡터 연산용 CUDA 학습 환경 확인표

벡터 검색 프로젝트를 재개할 때 참고하는 자료다. Qwen3-8B 추론 실험에는 [LLM 가속기 실행 환경](../llm-accelerator/environment.md)을 사용한다.

## 확정된 환경

| 항목 | 값 |
|---|---|
| GPU 실행 위치 | RunPod |
| GPU 후보 | A100 또는 RTX PRO 6000 |
| 학습 시간 | 하루 약 1시간 |
| 로컬 개발 경험 | 백엔드 개발, Docker 서비스 배포 |
| Rust 경험 | 처음 |
| CUDA 경험 | 처음 |

로컬 Mac은 편집, Git, SSH 접속에 사용한다. NVIDIA GPU가 필요한 컴파일, 실행, 측정은
RunPod Linux 컨테이너에서 수행한다.

## GPU 선택 기준

첫 실습은 벡터 덧셈이므로 대용량 VRAM이나 최고 성능 GPU가 필요하지 않다.
다음 조건을 만족하는 가장 저렴한 GPU를 선택한다.

- NVIDIA Ampere 이상
- Linux x86_64 환경
- NVIDIA Driver 580 이상
- CUDA Toolkit 13.0 이상을 사용할 수 있는 이미지
- Docker 또는 커스텀 이미지 사용 가능

A100은 Ampere `sm_80` 계열이라 조건을 만족한다. RTX PRO 6000의 정확한 세대와
Compute Capability는 배포 후 확인한다. 이름만 보고 아키텍처를 가정하지 않는다.

## Pod 배포 후 수집할 정보

아직 설치하지 않는다. 환경 구축 단계에서 아래 결과를 [학습 기록](study-progress.md)에 남긴다.

```bash
nvidia-smi
nvcc --version
rustc --version
cargo --version
uname -a
cat /etc/os-release
```

Python과 PyTorch가 있는 이미지라면 다음도 확인한다.

```bash
python -c "
import torch
print('PyTorch:', torch.__version__)
print('CUDA runtime:', torch.version.cuda)
print('GPU:', torch.cuda.get_device_name(0))
print('Compute Capability:', torch.cuda.get_device_capability(0))
"
```

## 환경 분리 원칙

- 기존 vLLM Pod와 CUDA Rust 학습 Pod를 분리한다.
- 학습 이미지에는 CUDA 13, Rust, LLVM/Clang과 프로파일러만 넣는다.
- 회사 모델, 인증정보, 데이터는 실습 Pod에 복사하지 않는다.
- 실습 결과는 Git에 저장하고, GPU가 필요하지 않을 때 Pod를 중지한다.
- RunPod Container Disk 초기화를 고려해 소스는 Git 또는 Volume에 보관한다.

## 환경 확정 전 남은 결정

- [ ] A100과 RTX PRO 6000 중 실제 GPU 선택
- [ ] 선택한 RunPod 인스턴스의 시간당 가격 확인
- [ ] Driver 버전 확인
- [ ] Compute Capability 확인
- [ ] CUDA Toolkit 13.x 이미지 결정
- [ ] 프로파일링 권한 사용 가능 여부 확인
