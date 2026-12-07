#[doc = "Register `IN_RESET_AVAIL_CH%s` reader"]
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
    #[doc = "Bit 0 - rx chan0 reset valid reg."]
    #[inline(always)]
    pub fn in_reset_avail(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
#[doc = "`IN_RESET_AVAIL_CH%s` register"]
pub struct IN_RESET_AVAIL_CH_SPEC;
unsafe impl crate::RegisterSpec for IN_RESET_AVAIL_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x01;
}
