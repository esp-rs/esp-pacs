#[doc = "Register `OUT_DRT` writer"]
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
    #[doc = "Bits 0:7 - This register is used to configure directive output value of 8-channel dedicated GPIO."]
    #[inline(always)]
    pub fn value(&mut self) -> crate::FieldWriter<'_, OUT_DRT_SPEC, 8> {
        <crate::FieldWriter<'_, OUT_DRT_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`OUT_DRT` register"]
pub struct OUT_DRT_SPEC;
unsafe impl crate::RegisterSpec for OUT_DRT_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
