#[doc = "Register `SYS_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SYS_CFG` writer"]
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
    #[doc = "Bits 27:28 - Force download mode status. bit1: download boot1, bit0: download boot0."]
    #[inline(always)]
    pub fn force_download_boot_status(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bits 29:30 - Forces the chip into the download mode. 0b00: no operation, 0b01: download boot0 (UART/USB), 0b10: download boot1 (UART/SDIO), 0b11: no operation."]
    #[inline(always)]
    pub fn force_download_boot(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 29:30 - Forces the chip into the download mode. 0b00: no operation, 0b01: download boot0 (UART/USB), 0b10: download boot1 (UART/SDIO), 0b11: no operation."]
    #[inline(always)]
    pub fn force_download_boot(
        &mut self,
    ) -> crate::FieldWriter<'_, SYS_CFG_SPEC, 2, u8, crate::Safe> {
        <crate::FieldWriter<'_, SYS_CFG_SPEC, 2, u8, crate::Safe>>::new(self, 29)
    }
    #[doc = "Bit 31 - enable hp system reset by software or not 1: reset 0: no operation"]
    #[inline(always)]
    pub fn hpsys_sw_reset(&mut self) -> crate::BitWriter<'_, SYS_CFG_SPEC> {
        <crate::BitWriter<'_, SYS_CFG_SPEC>>::new(self, 31)
    }
}
#[doc = "`SYS_CFG` register"]
pub struct SYS_CFG_SPEC;
unsafe impl crate::RegisterSpec for SYS_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
