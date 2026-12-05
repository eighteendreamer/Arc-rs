//! 帧率无关的指数趋近；调用方传入 MotionClock 的时间。

#[derive(Clone, Copy, Debug)]
pub struct ExponentialSmoother {
    value: f64,
    last: f64,
}
impl ExponentialSmoother {
    pub fn new(value: f64, now: f64) -> Self {
        Self { value, last: now }
    }
    pub fn value(&self) -> f64 {
        self.value
    }
    /// 对齐 React Bits：每帧 dt 上限 50ms，误差小于 0.001 时停帧。
    pub fn advance(&mut self, target: f64, now: f64, tau_ms: f32, reduced: bool) -> f64 {
        let dt = (now - self.last).clamp(0.0, 0.05);
        self.last = now;
        let tau = if tau_ms.is_finite() {
            tau_ms.max(1.0) as f64 / 1000.0
        } else {
            0.2
        };
        self.value += (target - self.value) * (1.0 - (-dt / tau).exp());
        if reduced || (target - self.value).abs() < 0.001 {
            self.value = target;
        }
        self.value
    }
    /// 循环坐标归一化，平移整圈不改变运动的相对距离。
    pub fn shift(&mut self, offset: f64) {
        self.value -= offset;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exponential_frame_rate_and_retarget() {
        let mut a = ExponentialSmoother::new(0.0, 0.0);
        let mut b = a;
        for i in 1..=60 {
            a.advance(10.0, i as f64 / 60.0, 200.0, false);
        }
        for i in 1..=120 {
            b.advance(10.0, i as f64 / 120.0, 200.0, false);
        }
        assert!((a.value() - b.value()).abs() < 1e-10);
        let old = a.value();
        assert_eq!(a.advance(-2.0, 1.0, 200.0, false), old);
        assert_eq!(a.advance(-2.0, 1.01, 200.0, true), -2.0);
        a.shift(12.0);
        assert_eq!(a.value(), -14.0);
    }
    #[test]
    fn exponential_dt_cap_and_rest() {
        let mut a = ExponentialSmoother::new(0.0, 0.0);
        let v = a.advance(1.0, 10.0, 200.0, false);
        assert!((v - (1.0 - (-0.25_f64).exp())).abs() < 1e-10);
        for i in 1..=200 {
            a.advance(1.0, 10.0 + i as f64 * 0.016, 200.0, false);
        }
        assert_eq!(a.value(), 1.0);
    }
}
