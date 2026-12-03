#[doc = "Register `STATUS1_W1TC` writer"]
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
    #[doc = "Bits 0:2 - GPIO interrupt status clear register for GPIO32-34"]
    #[inline(always)]
    pub fn status1_w1tc(&mut self) -> crate::FieldWriter<'_, STATUS1_W1TC_SPEC, 3> {
        <crate::FieldWriter<'_, STATUS1_W1TC_SPEC, 3>>::new(self, 0)
    }
}
#[doc = "`STATUS1_W1TC` register"]
pub struct STATUS1_W1TC_SPEC;
unsafe impl crate::RegisterSpec for STATUS1_W1TC_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
