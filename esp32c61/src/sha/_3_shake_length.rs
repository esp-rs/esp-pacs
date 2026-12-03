#[doc = "Register `_3_SHAKE_LENGTH` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:10 - SHAKE output hash word length"]
    #[inline(always)]
    pub fn _3_shake_length(&mut self) -> crate::FieldWriter<'_, _3_SHAKE_LENGTH_SPEC, 11, u16> {
        <crate::FieldWriter<'_, _3_SHAKE_LENGTH_SPEC, 11, u16>>::new(self, 0)
    }
}
#[doc = "`_3_SHAKE_LENGTH` register"]
pub struct _3_SHAKE_LENGTH_SPEC;
unsafe impl crate::RegisterSpec for _3_SHAKE_LENGTH_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const RESET_VALUE: u32 = 0x32;
}
