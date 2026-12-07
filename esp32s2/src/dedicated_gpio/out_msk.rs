#[doc = "Register `OUT_MSK` writer"]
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
    #[doc = "Bits 0:7 - This register is used to configure updated output value of 8-channel dedicated GPIO."]
    #[inline(always)]
    pub fn out_value(&mut self) -> crate::FieldWriter<'_, OUT_MSK_SPEC, 8> {
        <crate::FieldWriter<'_, OUT_MSK_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - This register is used to configure channels which would be updated. 1: corresponding channel's output would be updated."]
    #[inline(always)]
    pub fn out_msk(&mut self) -> crate::FieldWriter<'_, OUT_MSK_SPEC, 8> {
        <crate::FieldWriter<'_, OUT_MSK_SPEC, 8>>::new(self, 8)
    }
}
#[doc = "`OUT_MSK` register"]
pub struct OUT_MSK_SPEC;
unsafe impl crate::RegisterSpec for OUT_MSK_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
