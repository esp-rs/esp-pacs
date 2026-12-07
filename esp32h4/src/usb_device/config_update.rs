#[doc = "Register `CONFIG_UPDATE` writer"]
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
    #[doc = "Bit 0 - Write 1 to this register would update the value of configure registers from APB clock domain to 48MHz clock domain."]
    #[inline(always)]
    pub fn config_update(&mut self) -> crate::BitWriter<'_, CONFIG_UPDATE_SPEC> {
        <crate::BitWriter<'_, CONFIG_UPDATE_SPEC>>::new(self, 0)
    }
}
#[doc = "`CONFIG_UPDATE` register"]
pub struct CONFIG_UPDATE_SPEC;
unsafe impl crate::RegisterSpec for CONFIG_UPDATE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
