#[doc = "Register `INT_ENA_SET` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INT_ENA_SET` writer"]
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
    #[doc = "Bit 0 - Write 1 to enable TWAIFD_RXI_INT."]
    #[inline(always)]
    pub fn rxi_int_ena_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Write 1 to enable TWAIFD_TXI_INT."]
    #[inline(always)]
    pub fn txi_int_ena_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Write 1 to enable TWAIFD_EWLI_INT."]
    #[inline(always)]
    pub fn ewli_int_ena_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Write 1 to enable TWAIFD_DOI_INT."]
    #[inline(always)]
    pub fn doi_int_ena_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Write 1 to enable TWAIFD_FCSI_INT."]
    #[inline(always)]
    pub fn fcsi_int_ena_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Write 1 to enable TWAIFD_ALI_INT."]
    #[inline(always)]
    pub fn ali_int_ena_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Write 1 to enable TWAIFD_BEI_INT."]
    #[inline(always)]
    pub fn bei_int_ena_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Write 1 to enable TWAIFD_OFI_INT."]
    #[inline(always)]
    pub fn ofi_int_ena_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Write 1 to enable TWAIFD_RXFI_INT."]
    #[inline(always)]
    pub fn rxfi_int_ena_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Write 1 to enable TWAIFD_BSI_INT."]
    #[inline(always)]
    pub fn bsi_int_ena_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Write 1 to enable TWAIFD_RBNEI_INT."]
    #[inline(always)]
    pub fn rbnei_int_ena_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Write 1 to enable TWAIFD_TXBHCI_INT."]
    #[inline(always)]
    pub fn txbhci_int_ena_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Write 1 to enable TWAIFD_RXI_INT."]
    #[inline(always)]
    pub fn rxi_int_ena_mask(&mut self) -> crate::BitWriter<'_, INT_ENA_SET_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SET_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to enable TWAIFD_TXI_INT."]
    #[inline(always)]
    pub fn txi_int_ena_mask(&mut self) -> crate::BitWriter<'_, INT_ENA_SET_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SET_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Write 1 to enable TWAIFD_EWLI_INT."]
    #[inline(always)]
    pub fn ewli_int_ena_mask(&mut self) -> crate::BitWriter<'_, INT_ENA_SET_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SET_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Write 1 to enable TWAIFD_DOI_INT."]
    #[inline(always)]
    pub fn doi_int_ena_mask(&mut self) -> crate::BitWriter<'_, INT_ENA_SET_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SET_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Write 1 to enable TWAIFD_FCSI_INT."]
    #[inline(always)]
    pub fn fcsi_int_ena_mask(&mut self) -> crate::BitWriter<'_, INT_ENA_SET_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SET_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Write 1 to enable TWAIFD_ALI_INT."]
    #[inline(always)]
    pub fn ali_int_ena_mask(&mut self) -> crate::BitWriter<'_, INT_ENA_SET_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SET_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Write 1 to enable TWAIFD_BEI_INT."]
    #[inline(always)]
    pub fn bei_int_ena_mask(&mut self) -> crate::BitWriter<'_, INT_ENA_SET_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SET_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Write 1 to enable TWAIFD_OFI_INT."]
    #[inline(always)]
    pub fn ofi_int_ena_mask(&mut self) -> crate::BitWriter<'_, INT_ENA_SET_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SET_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Write 1 to enable TWAIFD_RXFI_INT."]
    #[inline(always)]
    pub fn rxfi_int_ena_mask(&mut self) -> crate::BitWriter<'_, INT_ENA_SET_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SET_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Write 1 to enable TWAIFD_BSI_INT."]
    #[inline(always)]
    pub fn bsi_int_ena_mask(&mut self) -> crate::BitWriter<'_, INT_ENA_SET_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SET_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Write 1 to enable TWAIFD_RBNEI_INT."]
    #[inline(always)]
    pub fn rbnei_int_ena_mask(&mut self) -> crate::BitWriter<'_, INT_ENA_SET_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SET_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Write 1 to enable TWAIFD_TXBHCI_INT."]
    #[inline(always)]
    pub fn txbhci_int_ena_mask(&mut self) -> crate::BitWriter<'_, INT_ENA_SET_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SET_SPEC>>::new(self, 11)
    }
}
#[doc = "`INT_ENA_SET` register"]
pub struct INT_ENA_SET_SPEC;
unsafe impl crate::RegisterSpec for INT_ENA_SET_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
