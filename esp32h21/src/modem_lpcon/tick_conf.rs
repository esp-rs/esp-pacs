#[doc = "Register `TICK_CONF` reader"]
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
    #[doc = "Bits 6:31"]
    #[inline(always)]
    pub fn pwr_tick_target(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 6) & 0x03ff_ffff)
    }
}
#[doc = "`TICK_CONF` register"]
pub struct TICK_CONF_SPEC;
unsafe impl crate::RegisterSpec for TICK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
