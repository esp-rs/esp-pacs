#[doc = "Register `NMI_MASK_DISABLE` writer"]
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
    #[doc = "Bits 0:31 - this field is used to disable NMI mask,it will not take effect immediately,only when the CPU executes to the trigger address will it start to cancel NMI mask"]
    #[inline(always)]
    pub fn nmi_mask_disable(&mut self) -> crate::FieldWriter<'_, NMI_MASK_DISABLE_SPEC, 32, u32> {
        <crate::FieldWriter<'_, NMI_MASK_DISABLE_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`NMI_MASK_DISABLE` register"]
pub struct NMI_MASK_DISABLE_SPEC;
unsafe impl crate::RegisterSpec for NMI_MASK_DISABLE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
