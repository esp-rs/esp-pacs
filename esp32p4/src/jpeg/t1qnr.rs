#[doc = "Register `T1QNR` writer"]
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
    #[doc = "Bits 0:31 - write this reg to configure 64 quantization coefficient in t1 table"]
    #[inline(always)]
    pub fn t1_qnr_val(&mut self) -> crate::FieldWriter<'_, T1QNR_SPEC, 32, u32> {
        <crate::FieldWriter<'_, T1QNR_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`T1QNR` register"]
pub struct T1QNR_SPEC;
unsafe impl crate::RegisterSpec for T1QNR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
