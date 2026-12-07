#[doc = "Register `INT_CLR` writer"]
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
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn zb_wake_process_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn modempwr_wake_process_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn ble_wake_process_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn wifi_wake_process_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn xtal_cali_wake_process_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn touch_wake_process_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn lpcpu_wake_process_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn appwr_wake_process_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 31)
    }
}
#[doc = "`INT_CLR` register"]
pub struct INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
