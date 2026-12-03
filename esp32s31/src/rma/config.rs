#[doc = "Register `CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONFIG` writer"]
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
    #[doc = "Bits 0:1 - Configures the RMA module. \\\\ 00: REQUEST CERTIFICATE\\\\ 01: VERIFICATION CERTIFICATE\\\\ 10: FAST VERIFICATION\\\\"]
    #[inline(always)]
    pub fn work_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 3 - Whether enable JTAG after RMA pass. \\\\ 0: Do not enable JTAG \\\\ 1: Enable JTAG \\\\"]
    #[inline(always)]
    pub fn reuse_jtag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Whether enable DOWNLOAD_MODE after RMA pass. \\\\ 0: Do not enable DOWNLOAD mode\\\\ 1: Enable DOWNLOAD\\\\"]
    #[inline(always)]
    pub fn reuse_download(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Whether enable FORCE_SPI_BOOT after RMA pass. \\\\ 0: Do not enable FORCE_SPI_BOOT mode\\\\ 1: Enable FORCE_SPI_BOOT\\\\"]
    #[inline(always)]
    pub fn force_spi(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Whether use NONCE. \\\\ 0: Do not use NONCE\\\\ 1: Use NONCE\\\\"]
    #[inline(always)]
    pub fn use_nonce(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Whether use km to gnerate NONCE. \\\\ 0: Do not use KM to generate NONCE \\\\ 1: Use KM to generate NONCE\\\\"]
    #[inline(always)]
    pub fn use_km(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:14 - The length of USC."]
    #[inline(always)]
    pub fn usc_block_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures the RMA module. \\\\ 00: REQUEST CERTIFICATE\\\\ 01: VERIFICATION CERTIFICATE\\\\ 10: FAST VERIFICATION\\\\"]
    #[inline(always)]
    pub fn work_mode(&mut self) -> crate::FieldWriter<'_, CONFIG_SPEC, 2> {
        <crate::FieldWriter<'_, CONFIG_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 3 - Whether enable JTAG after RMA pass. \\\\ 0: Do not enable JTAG \\\\ 1: Enable JTAG \\\\"]
    #[inline(always)]
    pub fn reuse_jtag(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Whether enable DOWNLOAD_MODE after RMA pass. \\\\ 0: Do not enable DOWNLOAD mode\\\\ 1: Enable DOWNLOAD\\\\"]
    #[inline(always)]
    pub fn reuse_download(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Whether enable FORCE_SPI_BOOT after RMA pass. \\\\ 0: Do not enable FORCE_SPI_BOOT mode\\\\ 1: Enable FORCE_SPI_BOOT\\\\"]
    #[inline(always)]
    pub fn force_spi(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Whether use NONCE. \\\\ 0: Do not use NONCE\\\\ 1: Use NONCE\\\\"]
    #[inline(always)]
    pub fn use_nonce(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Whether use km to gnerate NONCE. \\\\ 0: Do not use KM to generate NONCE \\\\ 1: Use KM to generate NONCE\\\\"]
    #[inline(always)]
    pub fn use_km(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:14 - The length of USC."]
    #[inline(always)]
    pub fn usc_block_num(&mut self) -> crate::FieldWriter<'_, CONFIG_SPEC, 7> {
        <crate::FieldWriter<'_, CONFIG_SPEC, 7>>::new(self, 8)
    }
}
#[doc = "`CONFIG` register"]
pub struct CONFIG_SPEC;
unsafe impl crate::RegisterSpec for CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
