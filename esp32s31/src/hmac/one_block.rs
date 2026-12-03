#[doc = "Register `ONE_BLOCK` writer"]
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
    #[doc = "Bit 0 - Write 1 to indicate there is only one block which already contains padding bits and there is no need for padding."]
    #[inline(always)]
    pub fn set_one_block(&mut self) -> crate::BitWriter<'_, ONE_BLOCK_SPEC> {
        <crate::BitWriter<'_, ONE_BLOCK_SPEC>>::new(self, 0)
    }
}
#[doc = "`ONE_BLOCK` register"]
pub struct ONE_BLOCK_SPEC;
unsafe impl crate::RegisterSpec for ONE_BLOCK_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
