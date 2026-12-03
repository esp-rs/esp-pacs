#[doc = "Register `DPI_CONFIG_UPDATE` writer"]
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
    #[doc = "Bit 0 - write 1 to this bit to update dpi config register MIPI_DSI_BRG_DPI_*"]
    #[inline(always)]
    pub fn dpi_config_update(&mut self) -> crate::BitWriter<'_, DPI_CONFIG_UPDATE_SPEC> {
        <crate::BitWriter<'_, DPI_CONFIG_UPDATE_SPEC>>::new(self, 0)
    }
}
#[doc = "`DPI_CONFIG_UPDATE` register"]
pub struct DPI_CONFIG_UPDATE_SPEC;
unsafe impl crate::RegisterSpec for DPI_CONFIG_UPDATE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
