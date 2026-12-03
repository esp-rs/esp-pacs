#[doc = "Register `RST_CONF` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn rst_wifipwr(&mut self) -> crate::BitWriter<'_, RST_CONF_SPEC> {
        <crate::BitWriter<'_, RST_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn rst_coex(&mut self) -> crate::BitWriter<'_, RST_CONF_SPEC> {
        <crate::BitWriter<'_, RST_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn rst_i2c_mst(&mut self) -> crate::BitWriter<'_, RST_CONF_SPEC> {
        <crate::BitWriter<'_, RST_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn rst_lp_timer(&mut self) -> crate::BitWriter<'_, RST_CONF_SPEC> {
        <crate::BitWriter<'_, RST_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn rst_dcmem(&mut self) -> crate::BitWriter<'_, RST_CONF_SPEC> {
        <crate::BitWriter<'_, RST_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn rst_modem_power_ctrl(&mut self) -> crate::BitWriter<'_, RST_CONF_SPEC> {
        <crate::BitWriter<'_, RST_CONF_SPEC>>::new(self, 5)
    }
}
#[doc = "`RST_CONF` register"]
pub struct RST_CONF_SPEC;
unsafe impl crate::RegisterSpec for RST_CONF_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
