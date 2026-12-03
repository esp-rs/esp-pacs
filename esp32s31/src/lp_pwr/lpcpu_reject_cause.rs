#[doc = "Register `LPCPU_REJECT_CAUSE` reader"]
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
    #[doc = "Bits 0:30 - reject cause for lpcpu"]
    #[inline(always)]
    pub fn lpcpu_reject_cause(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x7fff_ffff)
    }
}
#[doc = "`LPCPU_REJECT_CAUSE` register"]
pub struct LPCPU_REJECT_CAUSE_SPEC;
unsafe impl crate::RegisterSpec for LPCPU_REJECT_CAUSE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
