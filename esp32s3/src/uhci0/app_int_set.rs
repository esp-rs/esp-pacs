#[doc = "Register `APP_INT_SET` writer"]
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
    #[doc = "Bit 0 - This bit is software interrupt trigger source of UHCI_APP_CTRL0_INT."]
    #[inline(always)]
    pub fn app_ctrl0_int_set(&mut self) -> crate::BitWriter<'_, APP_INT_SET_SPEC> {
        <crate::BitWriter<'_, APP_INT_SET_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - This bit is software interrupt trigger source of UHCI_APP_CTRL1_INT."]
    #[inline(always)]
    pub fn app_ctrl1_int_set(&mut self) -> crate::BitWriter<'_, APP_INT_SET_SPEC> {
        <crate::BitWriter<'_, APP_INT_SET_SPEC>>::new(self, 1)
    }
}
#[doc = "`APP_INT_SET` register"]
pub struct APP_INT_SET_SPEC;
unsafe impl crate::RegisterSpec for APP_INT_SET_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
