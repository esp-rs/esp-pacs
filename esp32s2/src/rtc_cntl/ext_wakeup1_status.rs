#[doc = "Register `EXT_WAKEUP1_STATUS` reader"]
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
    #[doc = "Bits 0:21 - Indicates the EXT1 wakeup status."]
    #[inline(always)]
    pub fn ext_wakeup1_status(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
}
#[doc = "`EXT_WAKEUP1_STATUS` register"]
pub struct EXT_WAKEUP1_STATUS_SPEC;
unsafe impl crate::RegisterSpec for EXT_WAKEUP1_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
