#[doc = "Register `CFG_UPDATE` writer"]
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
    #[doc = "Bit 0 - update the timing configurations"]
    #[inline(always)]
    pub fn conf_update(&mut self) -> crate::BitWriter<'_, CFG_UPDATE_SPEC> {
        <crate::BitWriter<'_, CFG_UPDATE_SPEC>>::new(self, 0)
    }
}
#[doc = "`CFG_UPDATE` register"]
pub struct CFG_UPDATE_SPEC;
unsafe impl crate::RegisterSpec for CFG_UPDATE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
