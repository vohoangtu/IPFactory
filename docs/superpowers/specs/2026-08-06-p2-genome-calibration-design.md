# WorldOS P2 — Hiệu chuẩn genome: thiết kế sửa lại

**Ngày:** 2026-08-06
**Thay thế phạm vi của:** `docs/superpowers/plans/2026-08-04-worldos-math-p2-genome-calibration.md`
**Nhánh:** `feat/worldos-p2-genome-calibration`

---

## 1. Vì sao phải sửa lại plan P2

Plan P2 viết ngày 2026-08-04, **trước** khi P1 chạy. P1 (merge `6388267`, 2026-08-06) cho ra
kết quả khác giả định của plan ở năm chỗ. Đây là danh sách đầy đủ, xếp theo mức nghiêm trọng.

### 1.1 Hàm mục tiêu gần như mù với chính vấn đề nó được giao

Plan cũ định nghĩa `spatial_diversity` là trung bình phương sai không gian của ba trường:
`entropy`, `knowledge_frontier`, `civ_fields.power`.

Nhưng entropy ghim ở 1.0 (trần clamp) từ khoảng tick 330 trở đi — đo thật trong P1, và đo cả
trên `main` tiền-P1 nên đây là khiếm khuyết có sẵn. Hệ quả: trong cửa sổ 500 tick cuối mà
`collapsed_to_uniform` dùng, thành phần entropy đóng góp **đúng 0**. Vòng search sẽ không bao
giờ nhận được tín hiệu thưởng cho việc sửa entropy.

Roadmap giao P2 gánh "cân bằng entropy làm mục tiêu tường minh". Plan cũ **không** làm điều đó;
nó chỉ cộng phương sai entropy vào một trung bình, nơi giá trị ấy bằng 0 theo cấu trúc.

### 1.2 Nơi P1 thật sự tạo ra đa dạng thì không được đo

P1 đo được `myth_belief` có phương sai 0.013–0.026 giữa các zone, và cascade phase khác nhau
theo zone (Normal / Famine / Riots / Collapse cùng một vũ trụ). Không chỉ số nào trong plan cũ
chạm tới `myth_belief`.

### 1.3 Task 4 của plan cũ kỳ vọng sai sự thật

Plan viết: *"test đa dạng của P1 vẫn đạt ≥8/10 seed (nên đạt cao hơn sau hiệu chuẩn)"*.
Thực tế: `test_zone_entropy_stays_heterogeneous_across_seeds` đạt **0/10** và đang `#[ignore]`.

### 1.4 Không gian search thiếu núm vặn quan trọng nhất

`BOUNDS` của plan cũ chỉ phủ 5 chiều của `KernelGenome`. P1 thêm một loạt hằng đặt tay chưa
hiệu chuẩn, và chúng điều khiển đa dạng trực tiếp hơn cả 5 chiều kia: `PARAM_SPREAD`
(`zone_params.rs`), `PRESSURE_SOURCE_GAIN`, `DEITY_TRAIT_SPEND`, `MAX_SCARS`, tốc độ tiêu tán
scar, ngưỡng khải lộ, tốc độ phai myth.

### 1.5 Mâu thuẫn cốt lõi: dò tham số không sửa được entropy

P1 đã thử số hạng tiêu tán `k·x·H` và **đo** được hai chế độ, cả hai đều thoái hoá:

| `k` | Kết quả | Hai zone tổ chức khác nhau |
|---|---|---|
| 0.03 | ghim 0.9985 (vẫn trần) | 0.99849408664 vs 0.99849408558 |
| 0.15 | sụp về 0.008 (sàn drift) | 0.008529 vs 0.008067 |

Không có cửa sổ ở giữa vì `structured_mass` (`x`) có attractor riêng hồi tiếp ngược về `H`:
hạ entropy → structure ngừng phân rã → `x` tăng → tiêu tán tăng thêm. Loop gain quá cao nên hệ
cho **phân nhánh** chứ không cho cân bằng nội.

Kết luận: **dò hệ số về mặt cấu trúc không sửa được entropy saturation.** Phải đổi dạng hàm.
Đó là việc thiết kế, không phải việc search — nên P2 phải gánh nó trước khi search có ý nghĩa.

---

## 2. Quyết định đã chốt

| Quyết định | Chọn |
|---|---|
| P2 có gánh việc thiết kế lại sink entropy không? | **Có** — thành giai đoạn riêng trước search |
| Thước đo "sink đã sửa xong" | Dùng lại **đúng 3 test đang `#[ignore]`**, không nới bar |
| Search chạm núm vặn đang là `const` bằng cách nào? | **Mở rộng `KernelGenome`**, đi qua proto→DTO→FE cùng 1 PR |
| Mở rộng bao nhiêu chiều? | **10** (5 hiện có + 5 mới) |
| Dạng hàm sink | **Phương án A** — sink vô điều kiện tuyến tính, tốc độ theo vùng |

Ba test được dùng làm thước đo, gỡ `#[ignore]` khi đạt:

- `engine/worldos-core/tests/heterogeneity.rs::test_zone_entropy_stays_heterogeneous_across_seeds`
  — phương sai không gian của entropy > 0.05 tại tick 2000 trên ≥8/10 seed
- `engine/worldos-core/src/systems/local_update.rs::test_entropy_does_not_saturate_without_rulers`
- `engine/worldos-core/src/systems/local_update.rs::test_entropy_separates_organised_from_ragged_zones`

---

## 3. Dạng hàm sink (Phương án A)

### 3.1 Chẩn đoán cần bám

Entropy hiện có **đúng một nguồn vô điều kiện** — `ENTROPY_DRIFT_PER_TICK = 0.003`, áp tại
`engine/worldos-core/src/systems/local_update.rs:59` — và **mọi sink đều có điều kiện**
(Ruler macro-agent, boost bùng nổ trí tuệ, hệ số `order` của vật liệu). Zone không có Ruler chỉ
đi lên: `+0.003 × 2000 = +6.0` trên thang `[0,1]`.

Dòng `local_update.rs:61` còn áp một **sàn cứng** `entropy.max(ENTROPY_DRIFT_PER_TICK)` — đây
chính là "sàn drift 0.008" mà chế độ `k = 0.15` của P1 rơi vào.

### 3.2 Dạng hàm

```
dH   = drift − λᵢ · H
λᵢ   = λ_base,ᵢ · (1 + κ · orderᵢ)
orderᵢ = clamp(structured_massᵢ / (base_massᵢ + ε), 0, 1)
```

- `λ_base,ᵢ` dẫn tất định theo vùng từ `(world_seed, zone_id)` — dùng lại đúng cơ chế
  `zone_params.rs` mà P1 đã dựng, không phát minh cơ chế mới
- `orderᵢ` là mức tổ chức của zone, **clamp vào `[0, 1]`**; công thức chuẩn hoá theo đúng
  mẫu đã có trong `universe_meta.rs` (`free_energy / (base_mass + 1e-6)`)
- `κ` và `λ_base` là hai chiều genome mới, nằm trong không gian search

**Ghi chú thiết kế:** bản thảo đầu dùng `tanh(orderᵢ / order_scale)` để bão hoà. Đã bỏ, vì
`order` sau clamp đã nằm trong `[0, 1]` — `tanh` trên miền đó gần như tuyến tính
(`tanh(1) = 0.76`) nên không bão hoà được gì, mà lại đẻ thêm một hằng đặt tay `order_scale`
đúng loại mà P2 tồn tại để loại bỏ. Clamp cho cận **chính xác**, `tanh` chỉ cho cận gần đúng.

### 3.3 Vì sao dạng này giải quyết được, trong khi `k·x·H` thì không

**Cân bằng đóng dạng.** `H*ᵢ = drift / λᵢ`. Chứng minh được bằng đại số, không phải dò trúng.
Với `λ_base ∈ [0.005, 0.015]` thì `H*` của một zone **không tổ chức** (`order = 0`) nằm trong
`[0.2, 0.6]` — cận của không gian search rơi ra từ mục tiêu chứ không từ tune.

**Clamp chặn loop gain — cận chính xác, không phải xấp xỉ.** Đây là điểm khác then chốt so với
lần thử của P1. Số hạng `k·x·H` tuyến tính theo `x` không chặn, nên khi `x` tăng thì tiêu tán
tăng không giới hạn — đó là cơ chế chạy thẳng xuống sàn ở `k = 0.15`. Ở đây `orderᵢ ∈ [0, 1]`
theo định nghĩa, nên với mọi giá trị `structured_mass` có thể xảy ra:

```
λᵢ  ∈ [λ_base,ᵢ ,  λ_base,ᵢ·(1 + κ)]
H*ᵢ ∈ [drift / (λ_base,ᵢ·(1 + κ)) ,  drift / λ_base,ᵢ]
```

Cả hai đầu đều **nội** miễn `λ_base > drift`. Đó là bất đẳng thức kiểm được, không phải quan sát
thực nghiệm — khác hẳn tình huống P1 rơi vào, nơi không có gì chặn `x` nên hệ phân nhánh.

Ràng buộc phải giữ: `λ_base > drift = 0.003`. Cận dưới 0.005 của chiều 6 đã thoả, nhưng test
phải khẳng định nó chứ không dựa vào việc cận được chọn khéo.

**Phương sai theo cấu trúc.** `var(H*) > 0` miễn `PARAM_SPREAD > 0`, vì `λ_base,ᵢ` khác nhau
giữa các zone. Tiêu chí 8/10 seed không còn phụ thuộc may rủi.

**Test thứ ba do `κ` gánh.** `test_entropy_separates_organised_from_ragged_zones` yêu cầu zone
tổ chức tốt tách khỏi zone tồi. Số hạng `κ · orderᵢ` làm đúng việc đó: zone tổ chức tốt có `λ`
lớn hơn nên `H*` **thấp hơn** — tổ chức xuất khẩu entropy, đúng ngữ nghĩa mong muốn. Khoảng
cách giữa zone tổ chức hoàn toàn và zone không tổ chức là `drift/λ_base · κ/(1+κ)`, nên `κ` phải
đủ lớn để khoảng cách đó vượt ngưỡng test — đây là ràng buộc cận **dưới** của `κ`, đo ở Task 2.

**Sink có điều kiện giữ nguyên.** Ruler và boost trí tuệ vẫn hoạt động, nhưng giờ là **điều biến
quanh `H*`** thay vì là thứ duy nhất ngăn trần. Sàn cứng ở `local_update.rs:61` bị bỏ.

### 3.4 Hai phương án đã cân nhắc và loại

**B — Drift bão hoà (logistic):** `dH = a(1 − H) − sink_có_điều_kiện`. Thay đổi nhỏ nhất, không
tốn chiều genome. **Loại vì:** zone không có sink điều kiện nào vẫn tiến tới 1, chỉ chậm hơn —
đúng chế độ hỏng đã đo vẫn sống sót.

**C — Sink gắn vào trường không hồi tiếp với H:** `dH = drift − λ·f(knowledge_frontier)·H`.
Tránh `structured_mass` hoàn toàn. **Loại vì:** `knowledge_frontier` bị bùng nổ trí tuệ đẩy lên,
mà chính boost đó lại giảm entropy → hồi tiếp mới, chỉ đổi đường đi. Chưa ai đo loop gain của
đường này, nên nó là rủi ro chưa biết chứ không phải rủi ro đã chặn.

---

## 4. Rủi ro và cách chặn

### R1 — Thế giới đóng băng vẫn qua được bài thi *(nghiêm trọng nhất)*

Test P1 chỉ đo phương sai **không gian** tại tick 2000. Một thế giới mà mỗi zone ngồi im ở
`H*ᵢ` khác nhau sẽ có variance > 0.05 và **pass**, dù không còn gì xảy ra. Phương án A dễ rơi
vào đúng đó vì nó tạo cân bằng theo thiết kế.

Ba lớp chặn:

1. **Cận trên của `λ` rơi ra từ chính `H*`.** `τ = 1/λ ≈ 67–200 tick` với `λ ∈ [0.005, 0.015]`
   — cùng bậc với nhịp sự kiện mục tiêu (1 sự kiện / 50 tick). Cân bằng **mềm**: sự kiện đẩy
   `H` đi, phải ~100 tick mới về. Đó là động lực học, không phải điểm chết.
2. **Chỉ số `temporal_variance` mới** trong `TrajectoryQuality`: phương sai của `H` **theo thời
   gian** trong từng zone, trung bình trên các zone. Thế giới đóng băng có variance không gian
   cao nhưng variance thời gian ≈ 0. Đây là chỉ số duy nhất bắt được trò lách này.
3. **Test mới** pin tính không-đóng-băng. **Không sửa 3 test P1** — giữ nguyên bar cũ, thêm bar
   bổ sung bên cạnh.

### R2 — Điểm cân bằng nội `(H, x)` có thể vẫn không tồn tại ở một phần dải λ/κ

Đúng thứ giết lần thử của P1. Lập luận ở §3.3 cho thấy `H*` bị chặn nội bằng đại số **với `x`
cho trước** — nhưng `x` có động lực học riêng, nên cái còn phải chứng minh là hệ **ghép**
`(H, x)` có điểm bất động nội, chứ không phải riêng `H`. Đại số không trả lời được điều đó.

Chặn: **Task 2 là cổng đo bắt buộc** — quét lưới `λ_base × κ`, chạy tới trạng thái dừng, ghi
`(H, x)` cuối cho từng ô, và kiểm tra có cửa sổ nội liên thông hay không. Đây đúng là phép đo mà
P1 chỉ làm ở **hai điểm** (`k = 0.03` và `k = 0.15`) rồi kết luận không có cửa sổ ở giữa; lưới
đầy đủ hoặc xác nhận kết luận đó cho dạng hàm mới, hoặc chỉ ra cửa sổ.

Nếu quét cho thấy vẫn phân nhánh: **dừng ở Task 2**, ghi số đo, thiết kế lại dạng hàm — không đi
tiếp rồi phát hiện sau như P1.

### R3 — Snapshot cũ mang ngữ nghĩa entropy cũ

Giá trị entropy trong `universe_snapshots` hiện có sinh ra dưới luật "ghim 1.0"; sau khi sửa nó
ngồi ~0.2–0.6 → biểu đồ lịch sử có bậc nhảy tại tick chuyển đổi. Chặn: P3 đã dựng sẵn
`universe_snapshots.schema_version` (`SnapshotManager::SCHEMA_VERSION`) + dải cảnh báo FE
(`schemaVersion.ts`, `SnapshotPanel`) cho đúng tình huống này — **nâng lên 3 và dùng lại**,
không làm mới. Không backfill, theo quyết định đã chốt ở roadmap §2.4.

### R4 — Mở rộng genome làm vỡ vũ trụ đang tồn tại

Hàng cũ trong `universes.state_vector` thiếu 5 field mới. Chặn: `serde default` — P1 đã dùng
đúng cách này cho `StructuredScar.intensity`. **Default phải bằng đúng giá trị hằng hiện tại**
để vũ trụ cũ không đổi quỹ đạo. Proto thêm field number mới → additive trên wire.

Bằng chứng cơ chế này hoạt động: **Task 1 phải giữ golden master không đổi.** Nếu hash đổi ở
Task 1, nghĩa là default không khớp hằng cũ — dừng lại và tìm nguyên nhân.

### R5 — Search tối ưu `J` bằng cách phá thứ khác

Chặn: toàn bộ 143 test hiện có + golden master là lưới chắn; chấm điểm đa seed (đã có trong
plan cũ) tránh chọn genome chỉ tình cờ tốt với một seed.

---

## 5. Kiến trúc

### 5.1 Ba giai đoạn có cổng riêng

```
Giai đoạn I   — Mở hợp đồng      : genome 5 → 10 chiều, default = hằng hiện tại
Giai đoạn II  — Sửa động lực học : đo trước → cài sink → gỡ 3 test cách ly
Giai đoạn III — Hiệu chuẩn        : bộ đo → hàm J → search → chốt genome → UI
```

Thứ tự có lý do: giai đoạn I **phải** golden master không đổi, và đó chính là bằng chứng cơ chế
`serde default` chặn được R4 — kiểm trước khi có thứ gì khác đổi để lẫn tín hiệu.

### 5.2 Đơn vị và ranh giới

| Đơn vị | Trạng thái | Một mục đích duy nhất |
|---|---|---|
| `engine/worldos-core/src/entropy_balance.rs` | **mới** | Quyết định entropy đi về đâu. `sink_rate(genome, world_seed, zone_id, order) -> f64` thuần hàm — test được mà không cần chạy tick |
| `engine/worldos-core/src/quality.rs` | **mới** | Đo chất lượng quỹ đạo |
| `engine/worldos-core/src/bin/calibrate.rs` | **mới** | Vòng search |
| `engine/worldos-core/src/types.rs` | sửa | `KernelGenome` +5 chiều |
| `engine/worldos-core/src/constants.rs` | sửa | Hằng cũ thành default của genome |
| `engine/worldos-core/src/systems/local_update.rs:59-61` | sửa | Gọi `entropy_balance`, **bỏ sàn cứng** dòng 61 |
| `engine/proto/worldos/simulation.proto` | sửa | +5 field number cho genome |
| `backend/.../EngineDriver.php` + DTO | sửa | Mang genome mở rộng |
| `frontend/src/shared/types/api.ts` | sửa | Genome + `GenomeComparison` |
| `backend/.../CompareGenomesAction.php` | **mới** | Endpoint so genome |
| `frontend/.../GenomeCompare.tsx` | **mới** | UI so genome |

Sink tách thành module riêng chứ không nhét vào `local_update.rs` (368 dòng, đang trộn nhiều
việc): cân bằng entropy là thứ phải đọc và chứng minh được độc lập.

### 5.3 Chuỗi hợp đồng

Theo quy tắc "breaking in place" của roadmap §1 — toàn bộ chuỗi đi trong **cùng một PR**:

```
types.rs (KernelGenome +5)
  → simulation.proto (+5 field number)
    → EngineDriver.php → DTO
      → shared/types/api.ts
        → GenomeCompare.tsx
```

### 5.4 Mười chiều genome

| # | Chiều | Nguồn | Ghi chú |
|---|---|---|---|
| 1–5 | `diffusion_rate`, `entropy_coefficient`, `mutation_rate`, `attractor_gravity`, `complexity_bonus` | đã có | giữ nguyên |
| 6 | `entropy_sink_rate` (`λ_base`) | **mới** | cận `[0.005, 0.015]`, từ `H*(order=0) = drift/λ_base ∈ [0.2, 0.6]`. Bất biến bắt buộc: `λ_base > drift` |
| 7 | `entropy_order_coupling` (`κ`) | **mới** | cận **dưới** từ khoảng cách tổ chức/tồi mà test thứ ba đòi; cận **trên** từ `H*` thấp nhất chấp nhận được. Cả hai chốt bằng số đo ở Task 2, không đoán trước |
| 8 | `param_spread` | `PARAM_SPREAD` (P1) | hiện 0.5 |
| 9 | `myth_fade_rate` | hằng P1 | trục đa dạng văn hoá |
| 10 | `scar_dissipation_rate` | hằng P1 | trục đa dạng văn hoá |

`MAX_SCARS` **để ngoài** — rời rạc, và là lưới an toàn chống phình state chứ không phải núm
chất lượng. `PRESSURE_SOURCE_GAIN` và `DEITY_TRAIT_SPEND` cũng để ngoài đợt này để giữ 10 chiều;
ghi vào backlog nếu search cho thấy cần.

**Bất biến ổn định phải giữ:** `diffusion_rate × spread_max × ψ_max < 1`. Với `ψ_max = 2.5` và
`spread_max` nay là **chiều search thứ 8** chứ không còn là hằng 1.5, cận trên của
`diffusion_rate` phải được ràng buộc **cùng lúc** với `param_spread`, không phải độc lập. Đây là
điểm khác plan cũ và phải có test riêng.

---

## 6. Bộ chỉ số chất lượng

| Chỉ số | Plan cũ | Sửa thành |
|---|---|---|
| `zone_diversity` | var(`entropy`, `knowledge_frontier`, `civ_fields.power`)/3 | **thêm `myth_belief`** — chỗ P1 chứng minh có biến thiên thật |
| `temporal_variance` | *không có* | **MỚI** — var theo thời gian của `H` trong từng zone. Bắt thế giới đóng băng (R1) |
| `event_density` | số sự kiện / 1000 tick | giữ, phạt hai đầu quanh mục tiêu 20 |
| `phase_entropy` | Shannon trên `CivilizationPhase` | giữ |
| `collapsed_to_uniform` | var đuôi < 0.001 | giữ — giờ mới có nghĩa vì entropy hết ghim |

Hàm mục tiêu `J` thêm số hạng cho `temporal_variance`, giữ nguyên cách phạt hai đầu của
`event_density` (thế giới chết lặng và thế giới sụp đổ liên miên đều tệ).

---

## 7. Task và cổng

| # | Task | Golden master |
|---|---|---|
| 1 | Genome 5→10 chiều + chuỗi hợp đồng, default = hằng cũ | **KHÔNG đổi** ← bằng chứng R4 |
| 2 | Quét lưới `λ×κ`, **đo** điểm cân bằng nội `(H,x)`, ghi kết quả | không sửa kernel |
| 3 | Cài `entropy_balance.rs`, gỡ 3 `#[ignore]`, thêm test không-đóng-băng | **re-baseline #1** |
| 4 | `quality.rs` — bộ đo có trục thời gian + `myth_belief` | không đổi |
| 5 | Hàm mục tiêu `J` | không đổi |
| 6 | `bin/calibrate.rs` — search 10 chiều + test bất biến `βψ < 1` ghép đôi | không đổi |
| 7 | Chạy hiệu chuẩn, chốt genome mặc định, ghi kết quả | **re-baseline #2** |
| 8 | `CompareGenomesAction` + `GenomeCompare` UI | không đổi |

**Task 2 là cổng quan trọng nhất.** Nếu quét lưới cho thấy vẫn phân nhánh, **dừng lại ở đó** và
thiết kế lại dạng hàm — không đi tiếp rồi phát hiện sau như P1 đã làm.

---

## 8. Chiến lược test

Theo tiền lệ đã có của dự án (P0/P1/P3): TDD, mỗi task viết test đỏ trước, và **đo thay vì tin**
ở mọi chỗ plan đưa ra một con số.

- Test Rust đặt inline trong `#[cfg(test)] mod tests` cuối file — trừ test nghiệm thu liên
  module thì đặt ở `tests/`
- Mọi thay đổi động lực học re-baseline golden master **trong cùng commit**, kèm lý do
- Bite-check: trước khi tin một test mới, xoá hẳn phần implementation nó nhắm tới và xác nhận nó
  đỏ thật — P0 đã có hai test *không thể đỏ* lọt qua vì bỏ bước này

---

## 9. Nghiệm thu P2

- [ ] 3 test P1 gỡ `#[ignore]` và **xanh**; test không-đóng-băng xanh
- [ ] `J` của genome mới cao hơn baseline **≥20%**, ghi trong
      `docs/superpowers/specs/2026-08-06-genome-calibration-results.md`
- [ ] UI so được ≥2 genome cạnh nhau
- [ ] Toàn bộ Rust / PHP / FE xanh; golden master re-baseline **đúng 2 lần**, mỗi lần có lý do
      trong commit
- [ ] `.dev_status.md` đã cập nhật

---

## 10. Ghi chú môi trường

Máy này **không có Docker**. Mọi lệnh `DC exec ...` trong plan cũ phải đổi sang:

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test --workspace'
incus exec ipfactory -- sh -c 'cd /work/backend && php artisan test'
incus exec ipfactory -- sh -c 'cd /work/frontend && npm run test -- --pool=threads'
```

- Repo mount tại `/work` trong container `ipfactory`
- Cargo ở `/root/.cargo/bin`, phải thêm vào `PATH`
- Vitest **bắt buộc** `--pool=threads` (pool `forks` crash trong Incus)
- Task 7 cần build `--release`; ước tính 20–40 phút, chạy nền

## 11. Nợ đã biết, không thuộc phạm vi P2

- 25 Feature test PHP đỏ có sẵn từ Session 15 — mỗi cái một quyết định sản phẩm, cần phiên riêng
- `IntelligenceExplosionTest::test_meta_learning_and_theory_discovery` là flake stochastic
  (~1/5), đã ghi nhận từ P0
- Luồng advance chạy `RuntimePipeline` chứ không phải `SimulationTickPipeline` nơi `RuleStage`
  sống — chặn `test_advance_saves_snapshot_then_rule_vm_fires_event_when_enabled`. Câu hỏi kiến
  trúc, không thuộc P2
