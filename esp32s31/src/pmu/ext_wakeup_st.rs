#[doc = "Register `EXT_WAKEUP_ST` reader"]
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
    #[doc = "Bits 0:20 - need_des"]
    #[inline(always)]
    pub fn ext_wakeup_status(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x001f_ffff)
    }
}
#[doc = "`EXT_WAKEUP_ST` register"]
pub struct EXT_WAKEUP_ST_SPEC;
unsafe impl crate::RegisterSpec for EXT_WAKEUP_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
