#[doc = "Register `SLC1_TX_SHAREMEM_END` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLC1_TX_SHAREMEM_END` writer"]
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
    #[doc = "Bits 0:31 - Configures SLC1 host to slave channel AHB end address boundary."]
    #[inline(always)]
    pub fn sdio_sdio_slc1_tx_sharemem_end_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - Configures SLC1 host to slave channel AHB end address boundary."]
    #[inline(always)]
    pub fn sdio_sdio_slc1_tx_sharemem_end_addr(
        &mut self,
    ) -> crate::FieldWriter<'_, SLC1_TX_SHAREMEM_END_SPEC, 32, u32> {
        <crate::FieldWriter<'_, SLC1_TX_SHAREMEM_END_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`SLC1_TX_SHAREMEM_END` register"]
pub struct SLC1_TX_SHAREMEM_END_SPEC;
unsafe impl crate::RegisterSpec for SLC1_TX_SHAREMEM_END_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_ffff;
}
