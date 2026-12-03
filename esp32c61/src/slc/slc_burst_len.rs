#[doc = "Register `SLC_BURST_LEN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLC_BURST_LEN` writer"]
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
    #[doc = "Bit 0 - Configures SLC0 host to slave channel AHB burst type."]
    #[inline(always)]
    pub fn sdio_slc0_txdata_burst_len(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures SLC0 slave to host channel AHB burst type."]
    #[inline(always)]
    pub fn sdio_slc0_rxdata_burst_len(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures SLC1 host to slave channel AHB burst type."]
    #[inline(always)]
    pub fn sdio_slc1_txdata_burst_len(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures SLC1 slave to host channel AHB burst type."]
    #[inline(always)]
    pub fn sdio_slc1_rxdata_burst_len(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures SLC0 host to slave channel AHB burst type."]
    #[inline(always)]
    pub fn sdio_slc0_txdata_burst_len(&mut self) -> crate::BitWriter<'_, SLC_BURST_LEN_SPEC> {
        <crate::BitWriter<'_, SLC_BURST_LEN_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures SLC0 slave to host channel AHB burst type."]
    #[inline(always)]
    pub fn sdio_slc0_rxdata_burst_len(&mut self) -> crate::BitWriter<'_, SLC_BURST_LEN_SPEC> {
        <crate::BitWriter<'_, SLC_BURST_LEN_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures SLC1 host to slave channel AHB burst type."]
    #[inline(always)]
    pub fn sdio_slc1_txdata_burst_len(&mut self) -> crate::BitWriter<'_, SLC_BURST_LEN_SPEC> {
        <crate::BitWriter<'_, SLC_BURST_LEN_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures SLC1 slave to host channel AHB burst type."]
    #[inline(always)]
    pub fn sdio_slc1_rxdata_burst_len(&mut self) -> crate::BitWriter<'_, SLC_BURST_LEN_SPEC> {
        <crate::BitWriter<'_, SLC_BURST_LEN_SPEC>>::new(self, 3)
    }
}
#[doc = "`SLC_BURST_LEN` register"]
pub struct SLC_BURST_LEN_SPEC;
unsafe impl crate::RegisterSpec for SLC_BURST_LEN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0f;
}
