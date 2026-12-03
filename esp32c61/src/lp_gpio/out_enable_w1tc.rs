#[doc = "Register `OUT_ENABLE_W1TC` writer"]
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
    #[doc = "Bits 0:6 - Configures whether or not to clear the output enable register LP_GPIO_ENABLE_REG of LP_GPIO0 ~ LP_GPIO6. \\\\ 0: Not clear\\\\ 1: The corresponding bit in LP_GPIO_ENABLE_REG will be cleared\\\\ Bit0 ~ bit6 are corresponding to LP_GPIO0 ~ LP_GPIO6. Bit7 ~ bit31 are invalid. \\\\ Recommended operation: use this register to clear LP_GPIO_ENABLE_REG.\\\\"]
    #[inline(always)]
    pub fn enable_w1tc(&mut self) -> crate::FieldWriter<'_, OUT_ENABLE_W1TC_SPEC, 7> {
        <crate::FieldWriter<'_, OUT_ENABLE_W1TC_SPEC, 7>>::new(self, 0)
    }
}
#[doc = "`OUT_ENABLE_W1TC` register"]
pub struct OUT_ENABLE_W1TC_SPEC;
unsafe impl crate::RegisterSpec for OUT_ENABLE_W1TC_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
