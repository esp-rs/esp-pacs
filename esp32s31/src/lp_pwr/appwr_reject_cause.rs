#[doc = "Register `APPWR_REJECT_CAUSE` reader"]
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
    #[doc = "Bits 0:30 - reject cause for appwr"]
    #[inline(always)]
    pub fn appwr_reject_cause(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x7fff_ffff)
    }
}
#[doc = "`APPWR_REJECT_CAUSE` register"]
pub struct APPWR_REJECT_CAUSE_SPEC;
unsafe impl crate::RegisterSpec for APPWR_REJECT_CAUSE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
