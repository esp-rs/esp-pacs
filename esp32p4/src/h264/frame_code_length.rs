#[doc = "Register `FRAME_CODE_LENGTH` reader"]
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
    #[doc = "Bits 0:23 - Represents current frame code byte length."]
    #[inline(always)]
    pub fn frame_code_length(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
}
#[doc = "`FRAME_CODE_LENGTH` register"]
pub struct FRAME_CODE_LENGTH_SPEC;
unsafe impl crate::RegisterSpec for FRAME_CODE_LENGTH_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
