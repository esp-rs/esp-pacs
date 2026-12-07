#[doc = "Register `RX_CH1_COUNTER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:20 - rx ch1 counter register"]
    #[inline(always)]
    pub fn rx_ch1_cnt(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x001f_ffff)
    }
}
#[doc = "`RX_CH1_COUNTER` register"]
pub struct RX_CH1_COUNTER_SPEC;
unsafe impl crate::RegisterSpec for RX_CH1_COUNTER_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
