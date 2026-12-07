#[doc = "Register `SRAM_DWR_CMD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SRAM_DWR_CMD` writer"]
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
    #[doc = "Bits 0:15 - For SPI0, when cache mode is enabled, it is the write command value of the command phase for SRAM."]
    #[inline(always)]
    pub fn cache_sram_usr_wr_cmd_value(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 28:31 - For SPI0, when cache mode is enabled, it is the length in bits of the command phase for SRAM. The register value shall be (bit_num-1)."]
    #[inline(always)]
    pub fn cache_sram_usr_wr_cmd_bitlen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - For SPI0, when cache mode is enabled, it is the write command value of the command phase for SRAM."]
    #[inline(always)]
    pub fn cache_sram_usr_wr_cmd_value(
        &mut self,
    ) -> crate::FieldWriter<'_, SRAM_DWR_CMD_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SRAM_DWR_CMD_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 28:31 - For SPI0, when cache mode is enabled, it is the length in bits of the command phase for SRAM. The register value shall be (bit_num-1)."]
    #[inline(always)]
    pub fn cache_sram_usr_wr_cmd_bitlen(&mut self) -> crate::FieldWriter<'_, SRAM_DWR_CMD_SPEC, 4> {
        <crate::FieldWriter<'_, SRAM_DWR_CMD_SPEC, 4>>::new(self, 28)
    }
}
#[doc = "`SRAM_DWR_CMD` register"]
pub struct SRAM_DWR_CMD_SPEC;
unsafe impl crate::RegisterSpec for SRAM_DWR_CMD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
