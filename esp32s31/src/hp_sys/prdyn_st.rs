#[doc = "Register `PRDYN_ST` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 1 - record memory power status"]
    #[inline(always)]
    pub fn rom_prdyn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 3 - record memory power status"]
    #[inline(always)]
    pub fn cpu_mem_prdyn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - record memory power status"]
    #[inline(always)]
    pub fn bitscrambler_mem_prdyn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 6 - record memory power status"]
    #[inline(always)]
    pub fn usb_mem_prdyn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - record memory power status"]
    #[inline(always)]
    pub fn rmt_mem_prdyn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - record memory power status"]
    #[inline(always)]
    pub fn ledc0_mem_prdyn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - record memory power status"]
    #[inline(always)]
    pub fn key_manager_mem_prdyn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - record memory power status"]
    #[inline(always)]
    pub fn vpu_mem_prdyn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 12 - record memory power status"]
    #[inline(always)]
    pub fn gdma_mem_prdyn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 14 - record memory power status"]
    #[inline(always)]
    pub fn uart_mem_prdyn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - record memory power status"]
    #[inline(always)]
    pub fn crypto_mem_prdyn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - record memory power status"]
    #[inline(always)]
    pub fn flash_mspi_mem_prdyn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - record memory power status"]
    #[inline(always)]
    pub fn psram_mspi_mem_prdyn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - record memory power status"]
    #[inline(always)]
    pub fn modem_mem_prdyn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - record memory power status"]
    #[inline(always)]
    pub fn ledc1_mem_prdyn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
}
#[doc = "`PRDYN_ST` register"]
pub struct PRDYN_ST_SPEC;
unsafe impl crate::RegisterSpec for PRDYN_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x000f_d7da;
}
