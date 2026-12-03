#[doc = "Register `SDIO_SLAVE_ECO_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SDIO_SLAVE_ECO_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - redundant registers for sdio_slave"]
    #[inline(always)]
    pub fn sdio_slave_rdn_result(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - redundant registers for sdio_slave"]
    #[inline(always)]
    pub fn sdio_slave_rdn_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - redundant registers for sdio_slave"]
    #[inline(always)]
    pub fn sdio_slave_sdio_clk_rdn_result(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - redundant registers for sdio_slave"]
    #[inline(always)]
    pub fn sdio_slave_sdio_clk_rdn_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - redundant registers for sdio_slave"]
    #[inline(always)]
    pub fn sdio_slave_sdclk_pad_rdn_result(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - redundant registers for sdio_slave"]
    #[inline(always)]
    pub fn sdio_slave_sdclk_pad_rdn_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1 - redundant registers for sdio_slave"]
    #[inline(always)]
    pub fn sdio_slave_rdn_ena(&mut self) -> crate::BitWriter<'_, SDIO_SLAVE_ECO_CONF_SPEC> {
        <crate::BitWriter<'_, SDIO_SLAVE_ECO_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 3 - redundant registers for sdio_slave"]
    #[inline(always)]
    pub fn sdio_slave_sdio_clk_rdn_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SDIO_SLAVE_ECO_CONF_SPEC> {
        <crate::BitWriter<'_, SDIO_SLAVE_ECO_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 5 - redundant registers for sdio_slave"]
    #[inline(always)]
    pub fn sdio_slave_sdclk_pad_rdn_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SDIO_SLAVE_ECO_CONF_SPEC> {
        <crate::BitWriter<'_, SDIO_SLAVE_ECO_CONF_SPEC>>::new(self, 5)
    }
}
#[doc = "`SDIO_SLAVE_ECO_CONF` register"]
pub struct SDIO_SLAVE_ECO_CONF_SPEC;
unsafe impl crate::RegisterSpec for SDIO_SLAVE_ECO_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
