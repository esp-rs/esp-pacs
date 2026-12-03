#[doc = "Register `INT_CLR` writer"]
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
    #[doc = "Bit 0 - Write 1 to clear UHCI_RX_START_INT."]
    #[inline(always)]
    pub fn rx_start(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to clear UHCI_TX_START_INT."]
    #[inline(always)]
    pub fn tx_start(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Write 1 to clear UHCI_RX_HUNG_INT."]
    #[inline(always)]
    pub fn rx_hung(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Write 1 to clear UHCI_TX_HUNG_INT."]
    #[inline(always)]
    pub fn tx_hung(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Write 1 to clear UHCI_SEND_S_REG_Q_INT."]
    #[inline(always)]
    pub fn send_s_reg_q(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Write 1 to clear UHCI_SEND_A_REG_Q_INT."]
    #[inline(always)]
    pub fn send_a_reg_q(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Write 1 to clear UHCI_OUTLINK_EOF_ERR_INT."]
    #[inline(always)]
    pub fn outlink_eof_err(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Write 1 to clear UHCI_APP_CTRL0_INT."]
    #[inline(always)]
    pub fn app_ctrl0(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Write 1 to clear UHCI_APP_CTRL1_INT."]
    #[inline(always)]
    pub fn app_ctrl1(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 8)
    }
}
#[doc = "`INT_CLR` register"]
pub struct INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x01ff;
}
