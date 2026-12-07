#[doc = "Register `MODEXP_START` writer"]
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
    #[doc = "Bit 0 - Set this bit to 1 to start the modular exponentiation."]
    #[inline(always)]
    pub fn modexp_start(&mut self) -> crate::BitWriter<'_, MODEXP_START_SPEC> {
        <crate::BitWriter<'_, MODEXP_START_SPEC>>::new(self, 0)
    }
}
#[doc = "`MODEXP_START` register"]
pub struct MODEXP_START_SPEC;
unsafe impl crate::RegisterSpec for MODEXP_START_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
