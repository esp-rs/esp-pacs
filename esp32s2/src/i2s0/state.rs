#[doc = "Register `STATE` reader"]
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
    #[doc = "Bit 0 - 1: I2S TX is in idle state. 0: I2S TX is at work."]
    #[inline(always)]
    pub fn tx_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
#[doc = "`STATE` register"]
pub struct STATE_SPEC;
unsafe impl crate::RegisterSpec for STATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x01;
}
