#[doc = "Register `ARB_LOST_CAP` reader"]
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
    #[doc = "Bits 0:4 - This register contains information about the bit position of losing arbitration."]
    #[inline(always)]
    pub fn arbitration_lost_capture(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "`ARB_LOST_CAP` register"]
pub struct ARB_LOST_CAP_SPEC;
unsafe impl crate::RegisterSpec for ARB_LOST_CAP_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
