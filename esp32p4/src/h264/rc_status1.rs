#[doc = "Register `RC_STATUS1` reader"]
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
    #[doc = "Bits 0:26 - Represents all MB actual encoding bits sum value of one frame."]
    #[inline(always)]
    pub fn frame_enc_bits(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x07ff_ffff)
    }
}
#[doc = "`RC_STATUS1` register"]
pub struct RC_STATUS1_SPEC;
unsafe impl crate::RegisterSpec for RC_STATUS1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
