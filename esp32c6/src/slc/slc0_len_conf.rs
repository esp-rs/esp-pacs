#[doc = "Register `SLC0_LEN_CONF` writer"]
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
    #[doc = "Bits 0:19 - Configures the length of the data that the slave wants to send."]
    #[inline(always)]
    pub fn sdio_slc0_len_wdata(&mut self) -> crate::FieldWriter<'_, SLC0_LEN_CONF_SPEC, 20, u32> {
        <crate::FieldWriter<'_, SLC0_LEN_CONF_SPEC, 20, u32>>::new(self, 0)
    }
    #[doc = "Bit 20 - Configures this bit to 1 to write SDIO_SLC0_LEN_WDATA into SDIO_SLC0_LEN and SLCHOST_HOSTSLCHOST_SLC0_LEN."]
    #[inline(always)]
    pub fn sdio_slc0_len_wr(&mut self) -> crate::BitWriter<'_, SLC0_LEN_CONF_SPEC> {
        <crate::BitWriter<'_, SLC0_LEN_CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Configures this bit to 1 to add 1 to SDIO_SLC0_LEN and SLCHOST_HOSTSLCHOST_SLC0_LEN."]
    #[inline(always)]
    pub fn sdio_slc0_len_inc(&mut self) -> crate::BitWriter<'_, SLC0_LEN_CONF_SPEC> {
        <crate::BitWriter<'_, SLC0_LEN_CONF_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Configures this bit to 1 to add the value of SDIO_SLC0_LEN_WDATA to SDIO_SLC0_LEN and SLCHOST_HOSTSLCHOST_SLC0_LEN."]
    #[inline(always)]
    pub fn sdio_slc0_len_inc_more(&mut self) -> crate::BitWriter<'_, SLC0_LEN_CONF_SPEC> {
        <crate::BitWriter<'_, SLC0_LEN_CONF_SPEC>>::new(self, 22)
    }
}
#[doc = "`SLC0_LEN_CONF` register"]
pub struct SLC0_LEN_CONF_SPEC;
unsafe impl crate::RegisterSpec for SLC0_LEN_CONF_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const RESET_VALUE: u32 = 0x2000_0000;
}
