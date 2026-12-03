#[doc = "Register `MODEMPWR_CTRL` writer"]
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
    #[doc = "Bit 0 - software sleep request config for modempwr"]
    #[inline(always)]
    pub fn modempwr_sw_sleep_req(&mut self) -> crate::BitWriter<'_, MODEMPWR_CTRL_SPEC> {
        <crate::BitWriter<'_, MODEMPWR_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - software wakeup request config for modempwr"]
    #[inline(always)]
    pub fn modempwr_sw_wakeup_req(&mut self) -> crate::BitWriter<'_, MODEMPWR_CTRL_SPEC> {
        <crate::BitWriter<'_, MODEMPWR_CTRL_SPEC>>::new(self, 1)
    }
}
#[doc = "`MODEMPWR_CTRL` register"]
pub struct MODEMPWR_CTRL_SPEC;
unsafe impl crate::RegisterSpec for MODEMPWR_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
