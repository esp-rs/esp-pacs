#[doc = "Register `CMD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CMD` writer"]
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
    #[doc = "Bits 0:17 - Configures the SPI_CLK cycles of SPI CONF state. Measurement unit: SPI_CLK clock cycle.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn conf_bitlen(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0003_ffff)
    }
    #[doc = "Bit 23 - Configures whether or not to synchronize SPI registers from APB clock domain into SPI module clock domain. \\\\ 0: Not synchronize \\\\ 1: Synchronize \\\\ This bit is only used in SPI master transfer."]
    #[inline(always)]
    pub fn update(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Configures whether or not to enable user-defined command. \\\\ 0: Not enable \\\\ 1: Enable \\\\ An SPI operation will be triggered when the bit is set. This bit will be cleared once the operation is done. Can not be changed by CONF_buf."]
    #[inline(always)]
    pub fn usr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:17 - Configures the SPI_CLK cycles of SPI CONF state. Measurement unit: SPI_CLK clock cycle.\\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn conf_bitlen(&mut self) -> crate::FieldWriter<'_, CMD_SPEC, 18, u32> {
        <crate::FieldWriter<'_, CMD_SPEC, 18, u32>>::new(self, 0)
    }
    #[doc = "Bit 23 - Configures whether or not to synchronize SPI registers from APB clock domain into SPI module clock domain. \\\\ 0: Not synchronize \\\\ 1: Synchronize \\\\ This bit is only used in SPI master transfer."]
    #[inline(always)]
    pub fn update(&mut self) -> crate::BitWriter<'_, CMD_SPEC> {
        <crate::BitWriter<'_, CMD_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Configures whether or not to enable user-defined command. \\\\ 0: Not enable \\\\ 1: Enable \\\\ An SPI operation will be triggered when the bit is set. This bit will be cleared once the operation is done. Can not be changed by CONF_buf."]
    #[inline(always)]
    pub fn usr(&mut self) -> crate::BitWriter<'_, CMD_SPEC> {
        <crate::BitWriter<'_, CMD_SPEC>>::new(self, 24)
    }
}
#[doc = "`CMD` register"]
pub struct CMD_SPEC;
unsafe impl crate::RegisterSpec for CMD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
