#[doc = "Register `INT_RAW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INT_RAW` writer"]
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
    #[doc = "Bit 0 - The raw interrupt status of UHCI_RX_START_INT."]
    #[inline(always)]
    pub fn rx_start_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The raw interrupt status of UHCI_TX_START_INT."]
    #[inline(always)]
    pub fn tx_start_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The raw interrupt status of UHCI_RX_HUNG_INT."]
    #[inline(always)]
    pub fn rx_hung_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The raw interrupt status of UHCI_TX_HUNG_INT."]
    #[inline(always)]
    pub fn tx_hung_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The raw interrupt status of UHCI_SEND_S_REG_Q_INT."]
    #[inline(always)]
    pub fn send_s_reg_q_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The raw interrupt status of UHCI_SEND_A_REG_Q_INT."]
    #[inline(always)]
    pub fn send_a_reg_q_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The raw interrupt status of UHCI_OUT_EOF_INT."]
    #[inline(always)]
    pub fn out_eof_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - The raw interrupt status of UHCI_APP_CTRL0_INT."]
    #[inline(always)]
    pub fn app_ctrl0_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - The raw interrupt status of UHCI_APP_CTRL1_INT."]
    #[inline(always)]
    pub fn app_ctrl1_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The raw interrupt status of UHCI_RX_START_INT."]
    #[inline(always)]
    pub fn rx_start_int_raw(&mut self) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The raw interrupt status of UHCI_TX_START_INT."]
    #[inline(always)]
    pub fn tx_start_int_raw(&mut self) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The raw interrupt status of UHCI_RX_HUNG_INT."]
    #[inline(always)]
    pub fn rx_hung_int_raw(&mut self) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The raw interrupt status of UHCI_TX_HUNG_INT."]
    #[inline(always)]
    pub fn tx_hung_int_raw(&mut self) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The raw interrupt status of UHCI_SEND_S_REG_Q_INT."]
    #[inline(always)]
    pub fn send_s_reg_q_int_raw(&mut self) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The raw interrupt status of UHCI_SEND_A_REG_Q_INT."]
    #[inline(always)]
    pub fn send_a_reg_q_int_raw(&mut self) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - The raw interrupt status of UHCI_OUT_EOF_INT."]
    #[inline(always)]
    pub fn out_eof_int_raw(&mut self) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - The raw interrupt status of UHCI_APP_CTRL0_INT."]
    #[inline(always)]
    pub fn app_ctrl0_int_raw(&mut self) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - The raw interrupt status of UHCI_APP_CTRL1_INT."]
    #[inline(always)]
    pub fn app_ctrl1_int_raw(&mut self) -> crate::BitWriter<'_, INT_RAW_SPEC> {
        <crate::BitWriter<'_, INT_RAW_SPEC>>::new(self, 8)
    }
}
#[doc = "`INT_RAW` register"]
pub struct INT_RAW_SPEC;
unsafe impl crate::RegisterSpec for INT_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
