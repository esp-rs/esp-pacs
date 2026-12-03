#[doc = "Register `START` writer"]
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
    #[doc = "Bit 0 - Write 1 to start caculation of ECDSA Accelerator. This bit will be self-cleared after configuration."]
    #[inline(always)]
    pub fn start(&mut self) -> crate::BitWriter<'_, START_SPEC> {
        <crate::BitWriter<'_, START_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to input load done signal of ECDSA Accelerator. This bit will be self-cleared after configuration."]
    #[inline(always)]
    pub fn load_done(&mut self) -> crate::BitWriter<'_, START_SPEC> {
        <crate::BitWriter<'_, START_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Write 1 to input get done signal of ECDSA Accelerator. This bit will be self-cleared after configuration."]
    #[inline(always)]
    pub fn get_done(&mut self) -> crate::BitWriter<'_, START_SPEC> {
        <crate::BitWriter<'_, START_SPEC>>::new(self, 2)
    }
}
#[doc = "`START` register"]
pub struct START_SPEC;
unsafe impl crate::RegisterSpec for START_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
