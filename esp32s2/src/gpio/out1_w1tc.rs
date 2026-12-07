#[doc = "Register `OUT1_W1TC` writer"]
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
    #[doc = "Bits 0:21 - GPIO32 ~ 53 output value clear register. If the value 1 is written to a bit here, the corresponding bit in GPIO_OUT1_REG will be cleared. Recommended operation: use this register to clear GPIO_OUT1_REG."]
    #[inline(always)]
    pub fn out1_w1tc(&mut self) -> crate::FieldWriter<'_, OUT1_W1TC_SPEC, 22, u32> {
        <crate::FieldWriter<'_, OUT1_W1TC_SPEC, 22, u32>>::new(self, 0)
    }
}
#[doc = "`OUT1_W1TC` register"]
pub struct OUT1_W1TC_SPEC;
unsafe impl crate::RegisterSpec for OUT1_W1TC_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
