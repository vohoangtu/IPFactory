# WorldOS V6 — Mô hình toán học

Trích xuất trực tiếp từ mã nguồn kernel Rust (`engine/worldos-core`, `engine/worldos-grpc`),
không lấy từ tài liệu thiết kế. Mọi hằng số dẫn từ `worldos-core/src/constants.rs`
và các engine tương ứng.

---

## 0. Phân loại

WorldOS **không** phải mạng nơ-ron, không phải mô hình thống kê được ước lượng từ dữ liệu.
Về mặt toán học nó là:

> **Hệ động lực rời rạc lai (hybrid discrete dynamical system) trên đồ thị** — cụ thể là một
> *coupled map lattice* kiểu phản ứng–khuếch tán (reaction–diffusion), ghép với một tầng
> **chuyển pha rời rạc điều khiển bởi ngưỡng + hazard**, cộng sốc ngoại sinh giả ngẫu nhiên.

Ký hiệu tổng quát:

```
x(t+1) = 𝒯(x(t); G, Ω, ξ_t)
```

- `x` — vector trạng thái (liên tục + rời rạc)
- `G = (V, E)` — đồ thị vùng (zone), `N = |V|`
- `Ω` — tham số bất biến (genome + hằng số)
- `ξ_t` — nguồn "ngẫu nhiên" (thực tế phần lớn là **tất định**, xem §8)

Không có hàm mục tiêu, không có gradient, không có học. Đây là **mô phỏng tiến triển thuận**
(forward simulation), không phải mô hình suy luận.

---

## 1. Không gian trạng thái

### 1.1 Trạng thái vùng `Z_i`, i = 1..N

Biến liên tục (30 chiều):

| Ký hiệu | Trường mã nguồn | Miền |
|---|---|---|
| `m_i` | `base_mass` | ℝ₊ |
| `s_i` | `structured_mass` | `[0, m_i]` (bất biến cứng) |
| `ε_i` | `free_energy` | ℝ₊ |
| `H_i` | `entropy` | `[0,1]` |
| `σ_i` | `material_stress` | `[0,1]` |
| `κ_i` | `embodied_knowledge` | `[0,1]` |
| `φ_i` | `knowledge_frontier` | `[0, Θ_i]` |
| `Θ_i` | `tech_ceiling` | `[0,1]` |
| `q_i` | `inequality` | `[0,1]` |
| `τ_i` | `trauma` | `[0,1]` |
| `ζ_i` | `regional_scars` | `[0,1]` |
| `ρ_i` | `population_proxy` | `[0,1]` |
| `R_i` | `resource_capacity` | `[0,1]` |
| `w_i` | `wealth_proxy` | `[0,1]` |
| `C_i ∈ ℝ⁶` | `cultural` | `[0,1]⁶` |
| `Φ_i ∈ ℝ¹³` | `civ_fields` | `[0,1]¹³` |
| `P_i ∈ ℝ⁵` | `pressures` | `[0,1]⁵` |
| `(B_i, b_i, r_i)` | `eco_fields` | `[0,1]³` |

`C_i` = (tradition_rigidity, innovation_openness, collective_trust, violence_tolerance,
institutional_respect, myth_belief).

`Φ_i` = (survival, reproduction, wealth, power, knowledge, meaning, status, belonging,
authority, fear_macro, order_macro, entropy_macro, resonance).

Biến rời rạc (mode variables):

```
π_i ∈ {Normal, Famine, Riots, Collapse}                          — cascade phase
γ_i ∈ {Tribal, Agrarian, Kingdom, Empire, Industrial, Information} — civ phase
β_i ∈ {Barren, Tundra, Forest, Steppe, Desert, Ocean}             — biome
```

Overlay tùy chọn: `Q_i = (d_i, o_i, λ_i)` — superposition depth, observer presence, decay.

### 1.2 Trạng thái toàn cục

```
E_g   = entropy trung bình
K_c   = knowledge core
SCI   = Structural Coherence Index ∈ [0,1]
∇I    = instability gradient ∈ [0,1]
Φ_glob ∈ ℝ¹³ — trường vĩ mô
```

### 1.3 Tầng actor (SoA, tách khỏi kernel vùng)

Mỗi actor `a`: `(h_a, e_a, f_a, τ_a) ∈ [0,1]⁴` (hunger, energy, fear, trauma),
vector tính cách `θ_a ∈ [0,1]¹⁷`, trên đồ thị xã hội có trọng số `w_ab`.

**Tổng số chiều**: `≈ 30N + 13` (kernel) `+ 21A` (actor), với `A` tối đa 10⁶.

---

## 2. Toán tử tick

`run_all_systems` hợp thành theo đúng thứ tự này:

```
𝒯 = ℋ ∘ 𝒫 ∘ 𝒟 ∘ 𝒢 ∘ ℒ ∘ ℬ
```

| | Toán tử | Bản chất toán học |
|---|---|---|
| ℬ | layer_behavior | phân rã cảm xúc, FSM actor |
| ℒ | local_update | **phản ứng** — phi tuyến, tách theo vùng |
| 𝒢 | global_update | tổng hợp + trường vĩ mô + attractor |
| 𝒟 | diffusion | **khuếch tán** — Laplacian đồ thị, tuyến tính |
| 𝒫 | post_process | phân rã lượng tử, drift động cơ, `t += 1` |
| ℋ | history_tracker | trích xuất sự kiện (không đổi trạng thái động lực) |

Lớp bọc `tick_with_cascade` chạy `𝒯` rồi áp tầng **hazard/chuyển pha** (§6):

```
x(t+1) = 𝒞(𝒯(x(t)))
```

`run_advance` gọi `tick_with_cascade(..., max_cascade = 4)` mỗi tick.

---

## 3. Toán tử phản ứng ℒ (local update)

Áp độc lập cho từng vùng. Thứ tự trong một vùng là quan trọng (không giao hoán).

### 3.1 Sinh thái

Forest:
```
B_i ← min(1, B_i + 0.01(1 − H_i))
b_i ← min(1, b_i + 0.005(1 − σ_i))
```
Steppe: `B ← min(0.6, B+0.005)`, `b ← min(0.4, b+0.003)`
Tundra: `B ← min(0.3, B+0.001)`, `b ← min(0.2, b+0.001)`
Desert: `B ← max(0, B−0.001)`, `b ← max(0, b−0.001)`

Ứng suất tài nguyên:
```
r_i = clamp₀¹( 0.4·min(1, 1.5ρ_i) + 0.4(1 − b_i) + 0.2 H_i )
```

Chuyển biome (tất định, không hồi phục — **hấp thụ một chiều**):
```
Forest → Steppe   nếu r_i > 0.8 ∧ B_i < 0.3      (b ← 0.5b)
Steppe → Desert   nếu r_i > 0.9                   (B ← 0.2B)
```

Sụp đổ sinh thái: `r_i > 0.85 ∧ (H_i > 0.7 ∨ σ_i > 0.7) ⟹ π_i ← Collapse, τ_i += 0.3`

### 3.2 Tổ chức hoá vật chất và phân rã

Đây là hạt nhân nhiệt động học của mô hình:

```
α_i  = min( 0.01, (m_i − s_i)⁺ / (m_i + 10⁻⁶) )      — tỷ lệ khai thác
Δs_i = 0.1 · m_i · α_i                                — vật chất được cấu trúc hoá
s_i  ← s_i + Δs_i
H_i  ← H_i + k₁ · Δs_i,        k₁ = g_e · 0.01
s_i  ← max(0, s_i − 0.02 · H_i · s_i)                 — phân rã tỷ lệ với entropy
H_i  ← max(δ, min(1, H_i + δ)),   δ = 0.003           — drift nền
```

`g_e` = `genome.entropy_coefficient` (mặc định 1.0).

**Ý nghĩa**: tạo trật tự phải trả giá bằng entropy (`k₁Δs`), và trật tự tự phân rã với
tốc độ tỷ lệ thuận entropy. Đây là một mô hình phát biểu lại định luật 2 nhiệt động lực
học ở dạng heuristic — **không phải** entropy Boltzmann/Shannon, mà là một biến vô hướng
chuẩn hoá về `[0,1]` mang tên đó.

Điểm cân bằng của hệ con này (bỏ qua khuếch tán): với `x = s/m`,
```
Δs = 0.001·m(1−x)/(1)  ,  phân rã = 0.02·H·m·x
⟹ x* ≈ 0.001 / (0.001 + 0.02H)
```
Với `H = 0.3` ⟹ `x* ≈ 0.14`. Tức là tỷ lệ cấu trúc hoá ổn định rất thấp và giảm nhanh
theo entropy — hệ có thiên hướng ở gần trạng thái "chưa tổ chức".

### 3.3 Vật liệu hoạt động (material pressure)

Với mỗi vật liệu `m` trong vùng, hệ số cộng hưởng
```
ϱ(m) = 1.5 nếu #{vật liệu cùng slug} ≥ 2, ngược lại 1.0
I(m) = out_m · ϱ(m) · 0.01
```
tác động:
```
H_i  += c_ent(m)·I − c_ord(m)·I·0.5
κ_i  += c_inn(m)·I·10
ε_i  += c_gro(m)·I·5              (nếu c_gro > 0)
σ_i  += c_ent(m)·out_m·ϱ(m)·0.02
```

Lõi đệ quy (nested simulation) với độ chính xác `p = out_m`:
```
H^v ← min(1, H^v + 0.005(1−p))
κ^v ← min(1, κ^v + 0.01·p)
κ_i += κ^v · ℓ · 0.1        nếu κ^v > 0.5
H_i += H^v · ℓ · 0.05       nếu H^v > 0.9   (và σ_i += 0.1)
```
`ℓ` = `feedback_loop`.

### 3.4 Ứng suất và trường văn minh

```
depletion  d_i = 1 − s_i/m_i
fragility  f_i = H_i · s_i/(m_i + 10⁻⁶)
σ_i = clamp₀¹( 0.3 H_i + 0.2 d_i + 0.2 f_i + 0.3 ζ_i ) + Δσ_mat
```

Biên giới tri thức — hồi tiếp tuyến tính về trần:
```
φ_i ← min( Θ_i, φ_i + 0.001 (Θ_i − φ_i)⁺ )
```
Đây là quá trình hội tụ hình học với hằng số thời gian `1/0.001 = 1000` tick.

Sinh trường văn minh (`x = s_i/(m_i+10⁻⁶)`) — **ánh xạ đại số thuần, không có trạng thái**:
```
Φ.survival  = clamp( 0.4x + 0.6(1 − H) )
Φ.power     = clamp( 0.7x + 0.3κ )
Φ.wealth    = clamp( 0.8x + ε/(2m + 10⁻⁶) )
Φ.knowledge = clamp( 0.7κ + 0.3φ )
Φ.meaning   = clamp( 0.6·myth + 0.2(1 − σ) + 0.2H )
```

> Lưu ý: `Φ` bị **tính lại từ đầu mỗi tick**, nên nó không mang trí nhớ. Nhưng ở §5
> `Φ` lại bị nhân 0.4 (decay) rồi cộng số hạng khuếch tán. Hệ quả: giá trị `Φ` đi vào
> `refresh_aggregates` (và ra API) luôn nhỏ hơn ~60% so với công thức sinh ở trên.

### 3.5 Trôi văn hoá & phát hiện công nghệ

```
seed(i,t) = 31(w_id + t) + z_id + idx    (mod 2⁶⁴)
h₁ = (seed mod 10⁴)/10⁴
h₂ = ((17·seed + 1) mod 10⁴)/10⁴
Δ_k = (h_k − 0.5)·2·0.008,   k = 1,2

C.innovation_openness ← clamp(C.innovation_openness + Δ₁)
C.myth_belief         ← clamp(C.myth_belief + Δ₂)
```

Phát hiện công nghệ:
```
(13·seed mod 500) = 0  ∧  σ_i < 0.75  ∧  ρ_i > 0.1   ⟹   φ_i += 0.01
```

**Đây không phải nhiễu ngẫu nhiên.** Xem §8.1 — cả hai là dãy tất định có chu kỳ.

### 3.6 Macro agent

```
Ruler:  H_i ← max(0, H_i − 0.01 · clamp₀¹(strength))
```

---

## 4. Toán tử tổng hợp 𝒢

### 4.1 Trung bình toàn cục

```
E_g = (1/N) Σ H_i
K_c = (1/N) Σ κ_i
σ̄   = (1/N) Σ σ_i
SCI = clamp₀¹( 1 − (0.4 σ̄ + 0.2 E_g) )
∇I  = 2 (σ̄ − 0.5)⁺
```

`SCI` là **hàm affine giảm** của hai đại lượng trung bình — không có nội dung thông tin
độc lập, chỉ là chỉ số phái sinh.

### 4.2 Trường vĩ mô (Civilization Field Theory)

Hồi tiếp phi tuyến kiểu relaxation với hàm bão hoà:
```
F(t+1) = F(t) + η · tanh( S(x) − F(t) ),      η = 0.1
```
Điểm bất động: `F* = S(x*)`. Vì `|tanh| ≤ 1` nên `|ΔF| ≤ 0.1` mỗi tick — đây là **bộ
lọc thông thấp có giới hạn tốc độ**, không phải một hệ động lực độc lập.

Tín hiệu `S`:
```
S.survival   = clamp( 0.5(1 − σ̄ + 0.5 ρ̄) )
S.power      = clamp( 0.7 ρ̄ + 0.3 K_c )
S.wealth     = clamp( w̄ )
S.knowledge  = clamp( K_c )
S.meaning    = clamp( 0.6(1 − Ē_H + 0.4·resonance) )
S.authority  = clamp( 0.5 F.power + 0.5 F.order )
S.fear       = clamp( 0.8 σ̄ + 0.2 Ē_H )
S.order      = clamp( 1 − Ē_H )
S.entropy    = clamp( Ē_H )
S.resonance  = clamp( 0.5 F.meaning + 0.5(1 − Ē_H) )
```

Bốn tín hiệu cuối tạo thành hệ con **khép kín tuyến tính** trên `(authority, order, meaning,
resonance)`. Ma trận ghép nối có bán kính phổ < 1 ⟹ hội tụ về điểm bất động duy nhất
được xác định bởi `Ē_H` — nghĩa là toàn bộ "lý thuyết trường văn minh" quy về một hàm
của entropy trung bình.

### 4.3 Trường thế (potential fields)

```
P_i(t+1) = γ P_i(t) + λ · (1/|N_i|) Σ_{j∈N_i} (P_j(t) − P_i(t)),   γ = 0.97, λ = 0.1
```

**Không có số hạng nguồn.** Vì `γ < 1` và khuếch tán bảo toàn tổng, nên
`Σ P_i(t) → 0` theo cấp số nhân với tốc độ `0.97ᵗ`. Sau ~230 tick mọi áp lực
(war, economic, religious, migration, innovation) về 0 và ở đó vĩnh viễn, trừ khi
Laravel bơm giá trị từ ngoài. Mã nguồn có ghi chú `// Internal Deltas could be added here`
— tức là phần sinh áp lực chưa được cài.

Tình trạng y hệt xảy ra với `EmotionFieldEngine` (decay 0.01/tick, không nguồn):
trường cảm xúc về 0 sau 100 tick.

### 4.4 Nhận dạng archetype

Phân loại láng giềng gần nhất trong `ℝ⁸` với metric Euclid:
```
name* = argmin_A ‖A − Φ_glob‖₂ ,   A ∈ {6 prototype}
novel ⟺ min_A ‖A − Φ_glob‖₂ > 0.35
fork_recommendation = novel ∨ (∇I > 0.7)
```

### 4.5 Attractor văn minh

```
dist(i, a) = |z_id(i) − zone_id(a)| + 1
infl(i, a) = ( radius_a / dist(i,a) )^{decay_a}
Φ_i += A_a · infl(i,a) · 0.02      cho mỗi thành phần A ∈ {power, wealth, knowledge, meaning, survival}
```

> **Vấn đề hình học**: `dist` tính bằng hiệu số **ID vùng**, không phải khoảng cách trên
> đồ thị `G`. Nghĩa là "không gian" mà attractor tác động là thứ tự đánh số zone, không
> liên quan tới topology láng giềng dùng cho khuếch tán. Hai hình học mâu thuẫn nhau
> cùng tồn tại trong một mô hình.

### 4.6 Dark attractor

```
risk_i = min( 2, ( H_i/θ_H + τ_i/θ_τ + q_i/θ_q ) / 3 )
risk > 1  ⟹  pull = s_a · risk · 0.02
            H += 0.05 pull ; τ += 0.03 pull ; trust −= 0.04 pull
risk > 1.5 ⟹ xoá vật liệu ; s_i ← 0.95 s_i ; τ += 0.1
```

### 4.7 Bùng nổ trí tuệ — vòng hồi tiếp dương duy nhất

```
score_i = 0.4 φ_i + 0.3·min(1, ε_i/m_i) + 0.3·innov_i − 0.3 H_i
score_i > 0.6 ⟹ boost = 0.02·score
   κ += boost ; φ += boost ; Θ += 0.5 boost ; ε += 0.1·boost·m ; H −= 0.5 boost
```

Đây là chỗ duy nhất trong kernel mà `H` giảm và `Θ` tăng đồng thời ⟹ **hồi tiếp dương
tự củng cố**. Nó được kích hoạt bởi ngưỡng cứng 0.6 nên tạo ra hành vi bistable: hoặc
hệ không bao giờ chạm ngưỡng, hoặc chạm rồi bị hút về `H → 0, Θ → 1`.

### 4.8 Chuyển pha văn minh

Bậc thang ngưỡng đơn điệu, không hồi phục:
```
Tribal    → Agrarian    : s_i > 50
Agrarian  → Kingdom     : φ_i > 0.2
Kingdom   → Empire      : κ_i > 0.4
Empire    → Industrial  : ε_i/m_i > 0.6
Industrial→ Information : φ_i > 0.8
```

---

## 5. Toán tử khuếch tán 𝒟

Với mọi trường vô hướng `u` (áp cho `H`, `φ`, 6 chiều `C`, 8 chiều `Φ`):

```
Δu_i = β · ψ(π_i) · (1/|N_i|) · Σ_{j∈N_i} (u_j − u_i)
u_i ← clamp₀¹( u_i + Δu_i )
```

Dạng ma trận — đây chính là **Laplacian random-walk**:
```
u ← ( I − β Ψ L_rw ) u ,    L_rw = I − D⁻¹A
```

Tham số:
```
β = genome.diffusion_rate = 0.05
ψ(Normal)=1.0 , ψ(Famine)=1.3 , ψ(Riots)=1.8 , ψ(Collapse)=2.5
```

**Tính ổn định của lược đồ**: `L_rw` có phổ trong `[0, 2]`, nên Euler hiện ổn định khi
`βψ ≤ 1`. Ở đây `max βψ = 0.05 × 2.5 = 0.125 ≪ 1` ⟹ lược đồ ổn định vô điều kiện trong
dải tham số mặc định. Đây là điểm mạnh thực sự của thiết kế.

`φ` dùng hệ số riêng: `Δφ_i = 0.5 β ψ · ⟨φ_j − φ_i⟩`.

Ghost zone (sharding) tham gia khuếch tán như láng giềng chỉ-đọc — dòng chảy một chiều,
**không bảo toàn** qua biên shard.

### 5.1 Decay trường văn minh trước khuếch tán

```
Φ_i ← 0.4 · Φ_i + ΔΦ_diff
```
Hằng `FIELD_PRESERVATION_RATE = 0.4`.

### 5.2 Dòng dân cư

Áp lực dân số:
```
p_i = (ρ_i + 10⁻⁶) / (R_i^eff + 10⁻⁶)
R_i^eff = 1.5 R_i + 0.5                                nếu R_i > 0
        = (0.01 m_i + 1)(1 − 0.5σ_i) + 0.001 ε_i       ngược lại
```
Dòng chảy chỉ theo chiều giảm áp lực (rectified):
```
p_i > p_j ⟹ J_ij = min( 0.05 (p_i − p_j)/|N_i| , 0.1 )
ρ_i −= J_ij ,  ρ_j += J_ij
```

### 5.3 Dòng thương mại

```
J_ij = clamp_{±0.08}( 0.04 (w_i − w_j)/|N_i| )    chỉ tính khi id_i < id_j
w_i −= J_ij ,  w_j += J_ij
```
Bảo toàn `Σ w_i` **chính xác** trước khi clamp về `[0,1]`; clamp phá vỡ bảo toàn ở biên.
Vì chỉ chia cho bậc của đỉnh có ID nhỏ hơn, cường độ dòng chảy phụ thuộc vào cách
đánh số zone — một bất đối xứng nhân tạo.

---

## 6. Tầng lai 𝒞 — hazard và cascade

### 6.1 Áp lực

```
Π_i = clamp₀¹( 0.2 q_i + 0.3 H_i + 0.2 τ_i + 0.3 σ_i )
    + 0.05 · Σ_{army a ∈ i} strength_a · (1.5 nếu có leader)
```

### 6.2 Mô hình hazard

```
P_trans(Π) = 1 / (1 + exp(−k(Π − Π*))) ,   k = 8, Π* = 0.85
u_i,t      = ( hash(seed, t, i) mod 10⁴ ) / 10⁴
chuyển pha ⟺ Π_i ≥ Π*  ∧  u_i,t < P_trans(Π_i)
```

Vì có **cả** điều kiện ngưỡng cứng `Π ≥ Π*` lẫn sigmoid, xác suất hiệu dụng là:
```
P_eff(Π) = 𝟙[Π ≥ 0.85] · sigmoid(8(Π − 0.85)) ∈ [0.5, 1]
```
Tức là ngay khi vượt ngưỡng, xác suất chuyển pha đã là 50% — sigmoid không làm mềm
ngưỡng, nó chỉ điều biến nửa trên. Đây gần với một **automat ngưỡng có nhiễu** hơn là
mô hình hazard liên tục.

### 6.3 Chuỗi cascade

```
Normal → Famine → Riots → Collapse → (giữ Collapse)
```
Bước tăng khi chuyển:
```
Famine   : ΔH = +0.03 , Δτ = +0.02
Riots    : ΔH = +0.05 , Δτ = +0.04
Collapse : ΔH = +0.08 , Δτ = +0.06
```
Tại Collapse — **cơ chế reset tạo chu trình giới hạn**:
```
xoá toàn bộ vật liệu
H −= 0.1 , τ −= 0.05 , q −= 0.05
```
Lây lan sang láng giềng (không đổi pha của họ):
```
H_j += 0.05 , τ_j += 0.03 , q_j += 0.02
```
Phục hồi: `Π_i < 0.85 ⟹ π_i ← Normal` (nhảy thẳng, không qua trung gian).

**Hệ quả động lực học**: cặp (tăng khi cascade, giảm khi Collapse) tạo ra một
**vòng trễ (hysteresis loop)** trong không gian `(Π, π)`. Đây là nguồn dao động chính
của mô hình — không phải khuếch tán (khuếch tán chỉ đồng nhất hoá).

### 6.4 Meta-cycle

```
SCI < 0.3 ⟹ E_g += 0.3 ;  ∀i: H_i += 0.5, xoá vật liệu
```
> Hằng `META_CYCLE_SCI_THRESHOLD = 0.2` được khai báo nhưng **không được dùng**;
> `check_meta_cycle` hard-code 0.3.

### 6.5 Các cơ chế ngưỡng khác

```
Micro-mode        : Π_i > 0.8 → sinh agent
Deity intervention: ∃k, θ_k > 0.95
Cosmogenesis      : κ_i > 0.95 ∧ H_i < 0.05 ∧ SCI > 0.9 ∧ (t+i) mod 1000 = 0
Wavefunction      : d_i giảm về 0 khi o_i > 0.1
Black swan        : hash(seed,t) mod 10⁴ = 1 → H += 0.2, τ += 0.15
```

Overlay lượng tử:
```
d_i ← max(0, d_i − λ_i − 0.05 o_i)
o_i ← max(0, o_i − 0.01)
d_i < 0.01 ⟹ xoá overlay
```
Quan sát (observe): `H_i += cost`, `o_i ← min(1, o_i + 0.3)`.
Đây là mô hình *ẩn dụ* observer effect: quan sát tốn entropy và đẩy nhanh "sụp đổ hàm
sóng". Không có liên hệ toán học nào với cơ học lượng tử.

---

## 7. Tầng vi mô — actor

### 7.1 Động lực cơ bản

Với actor `a`, hành động do FSM (behavior graph) chọn theo archetype:
```
Δh = +0.03 · μ_tech
Δe = −0.02
Δτ = −0.01 + Σ_surge
```

Lây lan sợ hãi trên đồ thị xã hội (rectified, có trần):
```
Σ_surge = min( 0.4 , Σ_{b∈N(a)} (f_b − 0.4)⁺ · w_ab · 0.15 )
```

Hiệu ứng phe phái:
```
cùng phe   : loyalty += 0.005 w  ,  surge −= 0.01 w
khác phe   : loyalty −= 0.002(0.5+T) w ,  surge += 0.015(0.5+T) w
```
`T` = tension ngoại giao.

### 7.2 Hành động

```
Forage   (nếu h>0.3 ∧ U>0.4):  y = min(h, 0.2 + 0.1θ₇); Δh −= y ; Δe −= 0.15
                                U = 0.1 + 0.5θ₈ + 0.3θ₁
Flee     : Δe −= 0.2 ; Δτ −= 0.05
Socialize: Δe −= 0.05 ; Δτ −= 0.02
Breed    (nếu e>0.8 ∧ h<0.2): Δe −= 0.6 ; sinh con
Idle     : Δe += 0.01
```

Ghép sợ→chấn thương: `f > 0.3 ⟹ Δτ += 0.1 f (0.5 + θ₁₁)`

Cập nhật cuối (`ξ ~ U(−0.005, 0.005)`):
```
h' = clamp( h + Δh·M_h + ξ )
e' = clamp( e + Δe·M_e + ξ + bonus_saga )
τ' = clamp( τ + Δτ·M_τ )
f' = ( f + Σ_surge + ξ ) · mult_saga
```
`M_•` = hệ số edict; saga `GOLDEN_AGE` cho `mult=0.6, bonus=+0.05`, `CATASTROPHE` cho
`mult=2.0, bonus=−0.1`.

### 7.3 Đột biến tính cách — di truyền Lamarck

Trải nghiệm ghi thẳng vào genotype:
```
τ' > 0.8 ∧ τ < 0.6 ⟹ θ₁₁ += 0.05 (Fear) , θ₁₂ += 0.05 (Vengeance)
h' > 0.95          ⟹ θ₇  += 0.10 (Pragmatism) , θ₄ −= 0.05 (Empathy)
resource_Δ > 5     ⟹ θ₁₅ += 0.10 (Pride) , θ₁ += 0.05 (Ambition)
```

Sinh sản — đột biến đều theo chiều, biên độ phụ thuộc chỉ số:
```
θ_child,k = clamp( θ_parent,k + U(−r_k/2, r_k/2) )
r_k = 0.04  nếu k ∈ {5,6}   (Solidarity, Conformity — bảo thủ)
    = 0.20  nếu k ∈ {7,10}  (Pragmatism, RiskTolerance — biến động)
    = 0.10  ngược lại
r_k ← r_k/2 nếu vùng đang bị quan sát
```

### 7.4 Hàm hiệu dụng hành động

```
U(a, ctx) = base(archetype, ctx) + ⟨θ_a, w_ctx⟩ + noise
```
Tích vô hướng 17 chiều — mô hình lựa chọn tuyến tính, **không có softmax, không có
chuẩn hoá xác suất**. Hành động thực tế lại được chọn bởi FSM chứ không phải argmax của
`U`; `calculate_utility` chỉ được dùng rời rạc.

### 7.5 Động lực niềm tin

```
fit_aj  = Σ_k w_jk (θ_ak − 0.5)
Δfit    = clamp_{±0.05}( 0.01 · fit_aj )
sim(a,b)= ⟨θ_a, θ_b⟩ / (‖θ_a‖‖θ_b‖)                    — cosine, cắt về ≥ 0
peer_aj = Σ_{b: sim>0.2} sim(a,b)·x_bj / Σ sim(a,b)
Δcont   = clamp_{±0.05}( 0.1 (peer_aj − x_aj) )
x_aj    ← clamp₀¹( x_aj + Δfit + Δcont )
```

> **Số hạng lây lan không bao giờ hoạt động.** `compute_belief_outputs` gọi
> `update_alignments(..., actor_count = 1)`, và `compute_contagion_deltas` return sớm
> khi `actor_count ≤ 1`. Nên trong đường chạy thực tế `Δcont ≡ 0`, chỉ còn `Δfit`.
> Toàn bộ mô hình lây lan xã hội (cosine similarity + peer averaging) là mã chết.
> Cùng hàm đó còn có một lời gọi `update_alignments(&[], &[], 0)` bị vứt bỏ ngay.

### 7.6 Công nghệ

Phát hiện — Bernoulli mỗi actor mỗi tech mỗi tick:
```
p = (0.1 θ₁₀ + 0.05 θ₁)·0.01 + 0.2 · x_{a,0}
Bernoulli(p) ⟹ T_aj += 0.1
```
Lan truyền trên đồ thị xã hội:
```
T_src > T_dst ⟹ T_dst += (T_src − T_dst) · w · 0.05
```
Chỉ theo chiều cao→thấp ⟹ `max_a T_aj` đơn điệu không giảm — công nghệ không bao giờ
bị mất.

### 7.7 Trôi động cơ (vocation)

Làm mượt hàm mũ về mục tiêu là ánh xạ tuyến tính của trait:
```
M ← M + α (M* − M) ,   α = 0.05
```
```
M*_creation      = 0.4θ₈ + 0.3θ₁ + 0.3·curiosity_axiom
M*_destruction   = 0.7θ₁₂ + 0.3θ₂
M*_order         = 0.6θ₉ + 0.4θ₆
M*_chaos         = 0.8θ₁₀ + 0.2(1 − θ₉)
M*_self_pres     = 0.7θ₁₁ + 0.3θ₇
M*_altruism      = 0.6θ₄ + 0.4θ₅
M*_physical      = 0.5θ₀ + 0.5θ₁₅
M*_metaphysical  = 0.3θ₁₃ + 0.2θ₈ + 0.5·destiny_axiom
```
Hằng số thời gian `1/α = 20` tick.

Độ khớp nghề nghiệp: tích vô hướng thuần `⟨M_a, M_target⟩`, **không chuẩn hoá** ⟹
giá trị không so sánh được giữa các profile có chuẩn khác nhau.

---

## 8. Nguồn "ngẫu nhiên" — kiểm chứng thực nghiệm

Đây là phần sai lệch lớn nhất giữa mô hình được mô tả và mô hình được cài đặt.
Các kết quả dưới đây được kiểm chứng bằng mô phỏng số học nguyên trực tiếp từ công thức
trong mã nguồn.

### 8.1 Trôi văn hoá là sóng răng cưa, không phải nhiễu

`seed(t) = 31(w+t) + z + idx` ⟹ `seed` tăng **đúng 31 mỗi tick**.
```
h₁(t) = (seed mod 10⁴)/10⁴  ⟹  h₁(t+1) − h₁(t) = +0.0031  (mod 1)
```
Chuỗi 9 giá trị đầu: `0.0031, 0.0062, 0.0093, 0.0124, 0.0155, 0.0186, 0.0217, 0.0248, 0.0279`

Đây là một **đường dốc tuyến tính**, chu kỳ `10⁴/31 ≈ 322.6` tick. Do đó
`innovation_openness` không khuếch tán ngẫu nhiên mà thực hiện một **dao động tam giác
tất định chu kỳ ~323 tick**, biên độ tích luỹ tối đa `±0.008 × 161 ≈ ±1.3` (bị clamp).
Trung bình trên một chu kỳ ≈ 0.

`h₂` dùng nhân tử 17 ⟹ bước `+0.0527/tick`, chu kỳ 10⁴ tick — phân bố đều hơn nhưng
vẫn là quỹ đạo LCG tất định, tự tương quan hoàn toàn.

### 8.2 Phát hiện công nghệ là máy đếm nhịp

```
roll(t) = 13·seed(t) mod 500 ,  Δroll = 13×31 = 403 mod 500 ,  gcd(403,500)=1
```
Kiểm chứng: `roll = 0` tại `t = 499, 999, 1499, 1999, 2499, 2999, …` — **đúng 500 tick
một lần, không sai lệch**. Không phải quá trình Poisson; kỳ vọng đúng nhưng phương sai
bằng 0.

### 8.3 Black swan cũng có chu kỳ cố định

```
h(t) = ((seed_u + t)·31 + universe_id) · 0x9e3779b97f4a7c15  (mod 2⁶⁴)
kích hoạt ⟺ h mod 10⁴ = 1
```
Kiểm chứng trên 200 000 tick, nhiều seed khác nhau:

| seed | uid | số lần / 200k | các tick đầu | khoảng cách |
|---|---|---|---|---|
| 0 | 1 | 21 | 4692, 14996, 25300, 35604 | **10304** cố định |
| 42 | 7 | 20 | 8240, 18544, 28848, 39152 | **10304** cố định |
| 12345 | 3 | 20 | 4621, 14925, 25229, … | 10304 (lệch 1 lần do wrap 2⁶⁴) |

"Sự kiện thiên nga đen" xảy ra **đều đặn mỗi 10 304 tick**, chỉ khác pha theo seed.
Tần suất trung bình đúng như thiết kế (~10⁻⁴/tick) nhưng tính chất thống kê thì ngược
hoàn toàn: hoàn toàn dự đoán được, phương sai khoảng cách bằng 0. Một sự kiện hiếm mà
biết trước chính xác thời điểm thì không còn là thiên nga đen.

### 8.4 Con xúc xắc hazard là dãy phân bố đều nhưng tự tương quan

Với `seed=1, zone=0`, 20 000 tick: `mean = 0.5002`, `std = 0.2887` (đúng chuẩn của
`U[0,1]`), 10 000 giá trị phân biệt. Nhưng 12 giá trị đầu:
```
0.2331, 0.4662, 0.6993, 0.9324, 0.1655, 0.3986, 0.4701, 0.7032, 0.9363, 0.1694, …
```
Bước cố định `+0.2331` với wrap. Đây là dãy **low-discrepancy** (kiểu Weyl), không phải
i.i.d. Hệ quả: các vùng có `Π` gần ngưỡng sẽ chuyển pha theo **nhịp đồng bộ** thay vì
độc lập — tạo ra cộng hưởng giả tạo giữa các zone.

### 8.5 Ngẫu nhiên thật, phá vỡ tái lập — kể cả trong kernel

> **Đính chính (2026-08-04).** Bản đầu của mục này viết "kernel vùng tất định, chỉ tầng
> actor dùng `rand::random` ở ba chỗ". **Sai.** Kết luận đó dựa trên một lần grep chỉ tìm
> `rand::random`, bỏ sót `thread_rng` và `from_entropy`. Quét đầy đủ
> (`rand::|thread_rng|SystemTime|Instant::now|gen_bool|gen_range|gen::<`) cho ra **sáu**
> vị trí, trong đó có một nằm ngay trong kernel vùng.

| Vị trí | Cơ chế | Số lần rút |
|---|---|---|
| `worldos-core/src/systems/history_tracker.rs` | `rand::thread_rng()` | 10 |
| `worldos-grpc/src/calamity.rs` | `rand::thread_rng()` | 4 |
| `worldos-grpc/src/engine.rs:222` (`run_evaluate_rules`) | `StdRng::from_entropy()` | rules DSL |
| `worldos-grpc/src/engine.rs:306` (`compute_trait_outputs`) | `rand::random::<f32>()` | 1 |
| `worldos-grpc/src/engine.rs:646` (`assemble_actor_outputs`) | `rand::random::<f32>()` | 1 |
| `worldos-grpc/src/technology.rs:49` | `rand::random::<f32>()` | 1/actor/tech/tick |

`history_tracker::run` là bước 5 của `run_all_systems`, tức **bên trong** vòng tick của
kernel. Nó quyết định có phát sinh sự kiện lịch sử, danh nhân, cổ vật hay không —
`gen_bool(0.1)` cho sụp đổ, `gen_bool(0.05)` cho hoàng kim, `gen_bool(0.02)` cho danh
nhân, `gen_bool(0.01)` cho cổ vật — cộng `gen::<u64>()` cho ID và `gen_range` cho khối
lượng cổ vật.

⟹ **Kernel vùng KHÔNG tất định.** Hai vũ trụ cùng seed, cùng trạng thái đầu, chạy cùng
số tick sẽ cho lịch sử khác nhau.

Vì sao test `test_tick_determinism` vẫn xanh: nó chỉ so `global_entropy`, `sci` và
`embodied_knowledge` — ba đại lượng mà `history_tracker` không đụng tới. Chỉ
`test_snapshot_reproducibility` so toàn bộ state đã serialize, và nó fail **không đều**
(quan sát được ~1/10 lần chạy) vì các biến cố kia có xác suất thấp. Một test hồi quy
chỉ đỏ 10% số lần thì trên thực tế là một test im lặng.

Riêng `Breed` (`engine.rs:603`) dùng `StdRng::seed_from_u64(tick ^ id)` — tất định,
nhưng **không trộn `world_seed`**, nên hai vũ trụ khác seed cho đột biến con giống hệt.
Bốn chế độ ngẫu nhiên khác nhau cùng tồn tại trong một tick.

Hệ quả: mọi phân tích Lyapunov / attractor ở §9 mất ý nghĩa thống kê — không phân biệt
được phân kỳ do động lực học với phân kỳ do RNG.

---

## 9. Chỉ số quan sát và phân tích quỹ đạo

### 9.1 Chỉ số

```
order    = 1 − E_g
energy   = ln(1 + Σ_i Σ_m out_m)
ip_score = (1 − E_g)(1 − E_g/2)
```
`ip_score` là parabol theo `E_g`, đơn điệu giảm trên `[0,1]`, đạt 1 tại `E_g=0` và 0.5
tại `E_g=1` — không bao giờ về 0, một chỉ số nén thang đo.

`engine_health` và `stability_index = order` — cùng một thông tin, ba tên gọi.

### 9.2 Phát hiện attractor (`run_trajectory_analysis`)

Cho quỹ đạo `{x_t} ⊂ ℝᵈ`:
```
c        = (1/n) Σ x_t
Var      = (1/n) Σ ‖x_t − c‖²
bounded  ⟺ max_t ‖x_t − c‖ < 5√Var + 0.01
RR       = |{(i,j), i<j : ‖x_i − x_j‖ < θ}| / C(n,2)          — recurrence rate
recurrent⟺ 0.05 < RR < 0.90
transition tại i ⟺ ‖x_{i+1} − x_i‖ > 2.5 · mean step
```
Lấy mẫu thưa khi `C(n,2) > 5×10⁵`.

### 9.3 Ước lượng số mũ Lyapunov

Thuật toán kiểu Rosenstein:
```
∀i, tìm j* = argmin_{|i−j|≥3} ‖x_i − x_j‖
λ ≈ (1/(M·k)) Σ_i ln( ‖x_{i+k} − x_{j*+k}‖ / ‖x_i − x_{j*}‖ ) ,   k = min(5, n/4)
```
Diễn giải: `λ > 0` ⟹ hỗn loạn; `λ ≈ 0` ⟹ tựa tuần hoàn; `λ < 0` ⟹ hội tụ điểm bất động.

Cảnh báo: ước lượng này giả định quỹ đạo tất định. Với RNG ở §8.5 nó đo nhiễu chứ không
đo động lực học.

---

## 10. Tính chất toán học tổng thể

### 10.1 Bị chặn

Mọi biến liên tục đều đi qua `clamp₀¹` ít nhất một lần mỗi tick, cộng bất biến cứng
`s_i ≤ m_i`. Vậy không gian trạng thái là **hộp compact** `K = [0,1]^{30N+13} × ℝ₊^{2N}`.

⟹ **Mọi quỹ đạo bị chặn**, không thể phân kỳ. Kiểm chứng bằng test
`test_exhaustive_multi_tick_boundedness` (100 tick từ điều kiện đầu cực đoan `H=999`,
`φ=50000`). Đây là bảo đảm mạnh và có giá trị.

Hệ quả: mọi orbit đều có tập ω-giới hạn khác rỗng. Hệ luôn "ổn định" theo nghĩa
Lagrange — nhưng đó là do clamp, không phải do cấu trúc động lực học. Nói cách khác,
**tính ổn định ở đây là được áp đặt, không phải được suy ra**.

### 10.2 Co (contraction) và đồng nhất hoá

Toán tử khuếch tán `𝒟 = I − βΨL_rw` có:
```
‖𝒟‖ ≤ 1 ,  ker(L_rw) = span(𝟙)
```
⟹ 𝒟 là ánh xạ co về không gian con hằng số. Nếu chỉ có 𝒟, mọi vùng hội tụ về giá trị
chung với tốc độ `(1 − βψλ₂)ᵗ`, `λ₂` = độ lệch phổ đại số của `G`.

Vậy **nguồn duy nhất duy trì tính không đồng nhất giữa các vùng** là:
1. Cascade/Collapse (§6.3) — bơm entropy cục bộ rồi reset
2. Bùng nổ trí tuệ (§4.7) — hồi tiếp dương cục bộ
3. Trôi văn hoá (§3.5) — nhưng đã chứng minh là sóng răng cưa **đồng pha giữa các zone**
   (chỉ lệch bởi `z_id + idx`, tức lệch pha 0.0001 mỗi zone — gần như đồng bộ hoàn toàn)

Điểm 3 đặc biệt nghiêm trọng: cơ chế được thiết kế để tạo đa dạng thực tế lại đẩy mọi
vùng theo cùng một hướng cùng một lúc.

### 10.3 Đại lượng bảo toàn

- `Σ w_i` (thương mại): bảo toàn trước clamp
- `Σ ρ_i` (dân số): bảo toàn trước clamp
- Không có bảo toàn năng lượng/khối lượng: `ε_i` được sinh từ vật liệu không có nguồn,
  `m_i` bất biến (không tiêu hao)

⟹ Hệ **không** là hệ Hamilton, không có tích phân đầu, không có cấu trúc biến phân.

### 10.4 Phân loại điểm cân bằng

Bỏ qua cascade, hệ con `(s, H)` mỗi vùng có điểm bất động ổn định tại
`x* ≈ 0.001/(0.001 + 0.02H*)`, `H* = δ/(hệ số triệt tiêu)`. Với drift `δ = 0.003` và
không có cơ chế giảm entropy nào ngoài `order` của vật liệu và bùng nổ trí tuệ,
`H → 1` là **hấp thụ** trong cấu hình mặc định (không vật liệu, không ruler).

Tức là: **vũ trụ mặc định của WorldOS sẽ trôi về entropy tối đa**, và chỉ thoát được nhờ
can thiệp từ bên ngoài (vật liệu, ruler, attractor) do Laravel bơm vào. Đây là một lựa
chọn thiết kế nhất quán với chủ đề, nhưng nó có nghĩa mọi "văn minh phát triển" trong hệ
đều là kết quả của tham số hoá bên ngoài chứ không phải hiện tượng nội sinh.

### 10.5 Tính chiều và độ phức tạp

- Kernel: `O(N)` mỗi tick cho phản ứng, `O(|E|)` cho khuếch tán
- Actor: `O(A)` song song (rayon), nhưng lây lan niềm tin là `O(A²)` — không dùng được
  ở quy mô 10⁶ actor như tuyên bố (may thay nó đang là mã chết, §7.5)
- Phân tích quỹ đạo: `O(n²)` cặp, có lấy mẫu thưa ở 5×10⁵

---

## 11. Tóm tắt sai lệch giữa mô hình và cài đặt

| # | Vấn đề | Ảnh hưởng |
|---|---|---|
| 1 | Trôi văn hoá là sóng răng cưa chu kỳ ~323 tick, đồng pha mọi zone | Cơ chế tạo đa dạng thực chất tạo đồng bộ |
| 2 | Phát hiện công nghệ đúng 500 tick/lần, phương sai 0 | Không phải quá trình ngẫu nhiên |
| 3 | Black swan đúng 10 304 tick/lần | "Sự kiện hiếm không dự đoán được" hoàn toàn dự đoán được |
| 4 | Xúc xắc hazard là dãy Weyl tự tương quan | Chuyển pha các zone cộng hưởng giả |
| 5 | Sáu nguồn ngẫu nhiên không seed, gồm `thread_rng` **ngay trong kernel** (`history_tracker`) và `from_entropy` ở rules DSL | Toàn hệ mất tính tái lập; phân tích Lyapunov vô nghĩa. `test_snapshot_reproducibility` đỏ ~1/10 lần chạy |
| 6 | `PotentialFieldEngine` không có số hạng nguồn | 5 trường áp lực → 0 sau ~230 tick |
| 7 | `EmotionFieldEngine` không có nguồn, chỉ decay | Trường cảm xúc → 0 sau ~100 tick |
| 8 | Lây lan niềm tin bị vô hiệu (`actor_count = 1`) | Cosine similarity + peer averaging là mã chết |
| 9 | Attractor dùng khoảng cách theo **ID zone**, không theo đồ thị | Hai hình học mâu thuẫn trong một mô hình |
| 10 | `Φ` bị nhân 0.4 sau khi vừa được tính lại từ đầu | Trường văn minh xuất ra API thấp hơn công thức ~60% |
| 11 | `META_CYCLE_SCI_THRESHOLD = 0.2` khai báo nhưng dùng 0.3 | Hằng số chết, ngưỡng thực khác tài liệu |
| 12 | Hazard có **cả** ngưỡng cứng lẫn sigmoid | `P_eff ∈ [0.5, 1]`, sigmoid không làm mềm ngưỡng |
| 13 | `calculate_utility` (17D dot product) không dùng để chọn hành động | FSM quyết định, hàm hiệu dụng chỉ trang trí |
| 14 | Module test của `emotion_field.rs` tham chiếu `EmotionField.stress`, `apply_impulse`, `EmotionImpulse` — không tồn tại trong `types.rs`; `ecological_engine.rs` tham chiếu `Biome::__unused` | Các test này không biên dịch được dưới `cargo test` |

Mục 14 nên kiểm chứng bằng `DC exec engine cargo test` trong container (theo quy tắc dự
án là không chạy cargo trên host) — tôi kết luận từ đối chiếu tĩnh giữa test và định
nghĩa kiểu, chưa chạy trình biên dịch.

---

## 12. Đánh giá

**Điểm mạnh toán học thực sự:**
- Lược đồ khuếch tán ổn định vô điều kiện trong dải tham số (`βψ = 0.125 ≪ 1`)
- Tính bị chặn được bảo đảm bằng cấu trúc và được kiểm thử tới điều kiện cực đoan
- Tách sạch phản ứng / khuếch tán / tổng hợp theo kiểu ECS, tick là hàm thuần
- Bộ công cụ phân tích quỹ đạo (recurrence, Lyapunov, basin) đúng chuẩn học thuật

**Bản chất mô hình:**

Đây là mô hình **hiện tượng luận** (phenomenological), không phải mô hình cơ chế.
~120 hằng số ma thuật (`0.3`, `0.4`, `0.02`, `0.85`…) không được hiệu chuẩn từ dữ liệu
lịch sử hay xã hội học nào. Chúng được chọn để quỹ đạo "trông hợp lý", và mã nguồn nói
thẳng điều này: `tune for "healthy" band (variance oscillates)`.

Nghĩa là hệ được điều chỉnh để **dao động đẹp**, không phải để **dự báo đúng**. Nó là
một máy sinh câu chuyện có cấu trúc — điều đó hoàn toàn hợp lệ cho mục đích của dự án
(nền cho narrative/chronicle), nhưng bất kỳ tuyên bố nào về "mô phỏng văn minh" theo
nghĩa khoa học đều không được toán học ở đây chống đỡ.

**Liên hệ với câu hỏi về não bộ:**

Mô hình này không dùng cơ chế nào giống não. Không có học (không backprop, không
Hebbian, không plasticity), không có biểu diễn phân tán, không có thời gian liên tục.
Đột biến trait khi bị chấn thương (§7.3) là thứ gần "học" nhất, nhưng đó là quy tắc
`if-then` ghi cứng, không phải quá trình thích nghi.

Đúng hơn, WorldOS thuộc dòng **mô hình agent-based cổ điển** (Schelling, Sugarscape,
Axelrod) — mở rộng ra nhiều tầng và ghép với LLM ở tầng tường thuật. Trí tuệ trong hệ
này nằm ở LLM đọc trạng thái, không nằm trong động lực học.
