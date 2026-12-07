#[doc = "Register `RC_STATUS2` reader"]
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
    #[doc = "Bits 0:18 - Represents all MB actual luma QP sum value of one frame."]
    #[inline(always)]
    pub fn frame_qp_sum(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0007_ffff)
    }
}
#[doc = "`RC_STATUS2` register"]
pub struct RC_STATUS2_SPEC;
unsafe impl crate::RegisterSpec for RC_STATUS2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
