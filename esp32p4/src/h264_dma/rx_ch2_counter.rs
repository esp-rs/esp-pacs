#[doc = "Register `RX_CH2_COUNTER` reader"]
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
    #[doc = "Bits 0:10 - rx ch2 counter register"]
    #[inline(always)]
    pub fn rx_ch2_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x07ff) as u16)
    }
}
#[doc = "`RX_CH2_COUNTER` register"]
pub struct RX_CH2_COUNTER_SPEC;
unsafe impl crate::RegisterSpec for RX_CH2_COUNTER_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
