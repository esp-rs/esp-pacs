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
    #[doc = "Bit 0 - Set this bit to clear UART_THE RXFIFO_FULL_INT interrupt."]
    #[inline(always)]
    pub fn rxfifo_full(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to clear UART_TXFIFO_EMPTY_INT interrupt."]
    #[inline(always)]
    pub fn txfifo_empty(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to clear UART_PARITY_ERR_INT interrupt."]
    #[inline(always)]
    pub fn parity_err(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to clear UART_FRM_ERR_INT interrupt."]
    #[inline(always)]
    pub fn frm_err(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to clear UART_UART_RXFIFO_OVF_INT interrupt."]
    #[inline(always)]
    pub fn rxfifo_ovf(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set this bit to clear UART_DSR_CHG_INT interrupt."]
    #[inline(always)]
    pub fn dsr_chg(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to clear UART_CTS_CHG_INT interrupt."]
    #[inline(always)]
    pub fn cts_chg(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set this bit to clear UART_BRK_DET_INT interrupt."]
    #[inline(always)]
    pub fn brk_det(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Set this bit to clear UART_RXFIFO_TOUT_INT interrupt."]
    #[inline(always)]
    pub fn rxfifo_tout(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Set this bit to clear UART_SW_XON_INT interrupt."]
    #[inline(always)]
    pub fn sw_xon(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Set this bit to clear UART_SW_XOFF_INT interrupt."]
    #[inline(always)]
    pub fn sw_xoff(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Set this bit to clear UART_GLITCH_DET_INT interrupt."]
    #[inline(always)]
    pub fn glitch_det(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Set this bit to clear UART_TX_BRK_DONE_INT interrupt."]
    #[inline(always)]
    pub fn tx_brk_done(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Set this bit to clear UART_TX_BRK_IDLE_DONE_INT interrupt."]
    #[inline(always)]
    pub fn tx_brk_idle_done(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Set this bit to clear UART_TX_DONE_INT interrupt."]
    #[inline(always)]
    pub fn tx_done(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Set this bit to clear UART_RS485_PARITY_ERR_INT interrupt."]
    #[inline(always)]
    pub fn rs485_parity_err(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Set this bit to clear UART_RS485_FRM_ERR_INT interrupt."]
    #[inline(always)]
    pub fn rs485_frm_err(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Set this bit to clear UART_RS485_CLASH_INT interrupt."]
    #[inline(always)]
    pub fn rs485_clash(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Set this bit to clear UART_AT_CMD_CHAR_DET_INT interrupt."]
    #[inline(always)]
    pub fn at_cmd_char_det(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Set this bit to clear UART_WAKEUP_INT interrupt."]
    #[inline(always)]
    pub fn wakeup(&mut self) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, 19)
    }
}
#[doc = "`INT_CLR` register"]
pub struct INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x000f_ffff;
}
