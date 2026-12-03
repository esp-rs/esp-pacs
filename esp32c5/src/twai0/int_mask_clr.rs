#[doc = "Register `INT_MASK_CLR` writer"]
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
    #[doc = "Bit 0 - Write 1 to clear TWAIFD_RXI_INT_MASK_CLR ."]
    #[inline(always)]
    pub fn rxi_int_mask_clr(&mut self) -> crate::BitWriter<'_, INT_MASK_CLR_SPEC> {
        <crate::BitWriter<'_, INT_MASK_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to clear TWAIFD_TXI_INT_MASK_CLR ."]
    #[inline(always)]
    pub fn txi_int_mask_clr(&mut self) -> crate::BitWriter<'_, INT_MASK_CLR_SPEC> {
        <crate::BitWriter<'_, INT_MASK_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Write 1 to clear TWAIFD_EWLI_INT_MASK_CLR ."]
    #[inline(always)]
    pub fn ewli_int_mask_clr(&mut self) -> crate::BitWriter<'_, INT_MASK_CLR_SPEC> {
        <crate::BitWriter<'_, INT_MASK_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Write 1 to clear TWAIFD_DOI_INT_MASK_CLR ."]
    #[inline(always)]
    pub fn doi_int_mask_clr(&mut self) -> crate::BitWriter<'_, INT_MASK_CLR_SPEC> {
        <crate::BitWriter<'_, INT_MASK_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Write 1 to clear TWAIFD_FCSI_INT_MASK_CLR ."]
    #[inline(always)]
    pub fn fcsi_int_mask_clr(&mut self) -> crate::BitWriter<'_, INT_MASK_CLR_SPEC> {
        <crate::BitWriter<'_, INT_MASK_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Write 1 to clear TWAIFD_ALI_INT_MASK_CLR ."]
    #[inline(always)]
    pub fn ali_int_mask_clr(&mut self) -> crate::BitWriter<'_, INT_MASK_CLR_SPEC> {
        <crate::BitWriter<'_, INT_MASK_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Write 1 to clear TWAIFD_BEI_INT_MASK_CLR ."]
    #[inline(always)]
    pub fn bei_int_mask_clr(&mut self) -> crate::BitWriter<'_, INT_MASK_CLR_SPEC> {
        <crate::BitWriter<'_, INT_MASK_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Write 1 to clear TWAIFD_OFI_INT_MASK_CLR ."]
    #[inline(always)]
    pub fn ofi_int_mask_clr(&mut self) -> crate::BitWriter<'_, INT_MASK_CLR_SPEC> {
        <crate::BitWriter<'_, INT_MASK_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Write 1 to clear TWAIFD_RXFI_INT_MASK_CLR ."]
    #[inline(always)]
    pub fn rxfi_int_mask_clr(&mut self) -> crate::BitWriter<'_, INT_MASK_CLR_SPEC> {
        <crate::BitWriter<'_, INT_MASK_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Write 1 to clear TWAIFD_BSI_INT_MASK_CLR ."]
    #[inline(always)]
    pub fn bsi_int_mask_clr(&mut self) -> crate::BitWriter<'_, INT_MASK_CLR_SPEC> {
        <crate::BitWriter<'_, INT_MASK_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Write 1 to clear TWAIFD_RBNEI_INT_MASK_CLR ."]
    #[inline(always)]
    pub fn rbnei_int_mask_clr(&mut self) -> crate::BitWriter<'_, INT_MASK_CLR_SPEC> {
        <crate::BitWriter<'_, INT_MASK_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Write 1 to clear TWAIFD_TXBHCI_INT_MASK_CLR ."]
    #[inline(always)]
    pub fn txbhci_int_mask_clr(&mut self) -> crate::BitWriter<'_, INT_MASK_CLR_SPEC> {
        <crate::BitWriter<'_, INT_MASK_CLR_SPEC>>::new(self, 11)
    }
}
#[doc = "`INT_MASK_CLR` register"]
pub struct INT_MASK_CLR_SPEC;
unsafe impl crate::RegisterSpec for INT_MASK_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
