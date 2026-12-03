#[doc = "Register `INT_STAT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INT_STAT` writer"]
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
    #[doc = "Bit 0 - The masked interrupt status of TWAIFD_RXI_INT. Frame received interrupt."]
    #[inline(always)]
    pub fn rxi_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The masked interrupt status of TWAIFD_TXI_INT. Frame transmitted interrupt."]
    #[inline(always)]
    pub fn txi_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The masked interrupt status of TWAIFD_EWLI_INT. Error warning limit interrupt. When both TEC and REC are lower than EWL and one of the becomes equal to or higher than EWL, or when both TEC and REC become less than EWL, this interrupt is generated. When Interrupt is cleared and REC, or TEC is still equal to or higher than EWL, Interrupt is not generated again."]
    #[inline(always)]
    pub fn ewli_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The masked interrupt status of TWAIFD_DOI_INT. Data overrun interrupt. Before this Interrupt is cleared , STATUS\\[DOR\\] must be cleared to avoid setting of this Interrupt again."]
    #[inline(always)]
    pub fn doi_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The masked interrupt status of TWAIFD_FCSI_INT. Fault confinement state changed interrupt. Interrupt is set when node turns error-passive (from error-active), bus-off (from error-passive) or error-active (from bus-off after reintegration or from error-passive)."]
    #[inline(always)]
    pub fn fcsi_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The masked interrupt status of TWAIFD_ALI_INT. Arbitration lost interrupt."]
    #[inline(always)]
    pub fn ali_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The masked interrupt status of TWAIFD_BEI_INT. Bus error interrupt."]
    #[inline(always)]
    pub fn bei_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - The masked interrupt status of TWAIFD_OFI_INT. Overload frame interrupt."]
    #[inline(always)]
    pub fn ofi_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - The masked interrupt status of TWAIFD_RXFI_INT. RX buffer full interrupt."]
    #[inline(always)]
    pub fn rxfi_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - The masked interrupt status of TWAIFD_BSI_INT. Bit rate shifted interrupt."]
    #[inline(always)]
    pub fn bsi_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - The masked interrupt status of TWAIFD_RBNEI_INT. RX buffer not empty interrupt. Clearing this interrupt and not reading out content of RX Buffer via RX_DATA will re-activate the interrupt."]
    #[inline(always)]
    pub fn rbnei_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - The masked interrupt status of TWAIFD_TXBHCI_INT. TXT buffer HW command interrupt. Anytime TXT buffer receives HW command from CAN Core which changes TXT buffer state to \"TX OK\", \"Error\" or \"Aborted\", this interrupt will be generated."]
    #[inline(always)]
    pub fn txbhci_int_st(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - The masked interrupt status of TWAIFD_RXI_INT. Frame received interrupt."]
    #[inline(always)]
    pub fn rxi_int_st(&mut self) -> crate::BitWriter<'_, INT_STAT_SPEC> {
        <crate::BitWriter<'_, INT_STAT_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The masked interrupt status of TWAIFD_TXI_INT. Frame transmitted interrupt."]
    #[inline(always)]
    pub fn txi_int_st(&mut self) -> crate::BitWriter<'_, INT_STAT_SPEC> {
        <crate::BitWriter<'_, INT_STAT_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The masked interrupt status of TWAIFD_EWLI_INT. Error warning limit interrupt. When both TEC and REC are lower than EWL and one of the becomes equal to or higher than EWL, or when both TEC and REC become less than EWL, this interrupt is generated. When Interrupt is cleared and REC, or TEC is still equal to or higher than EWL, Interrupt is not generated again."]
    #[inline(always)]
    pub fn ewli_int_st(&mut self) -> crate::BitWriter<'_, INT_STAT_SPEC> {
        <crate::BitWriter<'_, INT_STAT_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The masked interrupt status of TWAIFD_DOI_INT. Data overrun interrupt. Before this Interrupt is cleared , STATUS\\[DOR\\] must be cleared to avoid setting of this Interrupt again."]
    #[inline(always)]
    pub fn doi_int_st(&mut self) -> crate::BitWriter<'_, INT_STAT_SPEC> {
        <crate::BitWriter<'_, INT_STAT_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The masked interrupt status of TWAIFD_FCSI_INT. Fault confinement state changed interrupt. Interrupt is set when node turns error-passive (from error-active), bus-off (from error-passive) or error-active (from bus-off after reintegration or from error-passive)."]
    #[inline(always)]
    pub fn fcsi_int_st(&mut self) -> crate::BitWriter<'_, INT_STAT_SPEC> {
        <crate::BitWriter<'_, INT_STAT_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The masked interrupt status of TWAIFD_ALI_INT. Arbitration lost interrupt."]
    #[inline(always)]
    pub fn ali_int_st(&mut self) -> crate::BitWriter<'_, INT_STAT_SPEC> {
        <crate::BitWriter<'_, INT_STAT_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - The masked interrupt status of TWAIFD_BEI_INT. Bus error interrupt."]
    #[inline(always)]
    pub fn bei_int_st(&mut self) -> crate::BitWriter<'_, INT_STAT_SPEC> {
        <crate::BitWriter<'_, INT_STAT_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - The masked interrupt status of TWAIFD_OFI_INT. Overload frame interrupt."]
    #[inline(always)]
    pub fn ofi_int_st(&mut self) -> crate::BitWriter<'_, INT_STAT_SPEC> {
        <crate::BitWriter<'_, INT_STAT_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - The masked interrupt status of TWAIFD_RXFI_INT. RX buffer full interrupt."]
    #[inline(always)]
    pub fn rxfi_int_st(&mut self) -> crate::BitWriter<'_, INT_STAT_SPEC> {
        <crate::BitWriter<'_, INT_STAT_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - The masked interrupt status of TWAIFD_BSI_INT. Bit rate shifted interrupt."]
    #[inline(always)]
    pub fn bsi_int_st(&mut self) -> crate::BitWriter<'_, INT_STAT_SPEC> {
        <crate::BitWriter<'_, INT_STAT_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - The masked interrupt status of TWAIFD_RBNEI_INT. RX buffer not empty interrupt. Clearing this interrupt and not reading out content of RX Buffer via RX_DATA will re-activate the interrupt."]
    #[inline(always)]
    pub fn rbnei_int_st(&mut self) -> crate::BitWriter<'_, INT_STAT_SPEC> {
        <crate::BitWriter<'_, INT_STAT_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - The masked interrupt status of TWAIFD_TXBHCI_INT. TXT buffer HW command interrupt. Anytime TXT buffer receives HW command from CAN Core which changes TXT buffer state to \"TX OK\", \"Error\" or \"Aborted\", this interrupt will be generated."]
    #[inline(always)]
    pub fn txbhci_int_st(&mut self) -> crate::BitWriter<'_, INT_STAT_SPEC> {
        <crate::BitWriter<'_, INT_STAT_SPEC>>::new(self, 11)
    }
}
#[doc = "`INT_STAT` register"]
pub struct INT_STAT_SPEC;
unsafe impl crate::RegisterSpec for INT_STAT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
