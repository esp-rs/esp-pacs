#[doc = "Register `REG_UPDATE` writer"]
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
    #[doc = "Bit 31 - Set this bit to update rx register configuration."]
    #[inline(always)]
    pub fn rx_reg_update(&mut self) -> crate::BitWriter<'_, REG_UPDATE_SPEC> {
        <crate::BitWriter<'_, REG_UPDATE_SPEC>>::new(self, 31)
    }
}
#[doc = "`REG_UPDATE` register"]
pub struct REG_UPDATE_SPEC;
unsafe impl crate::RegisterSpec for REG_UPDATE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
