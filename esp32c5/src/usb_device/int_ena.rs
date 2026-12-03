#[doc = "Register `INT_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INT_ENA` writer"]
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
    #[doc = "Bit 0 - The interrupt enable bit for the USB_SERIAL_JTAG_JTAG_IN_FLUSH_INT interrupt."]
    #[inline(always)]
    pub fn jtag_in_flush(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The interrupt enable bit for the USB_SERIAL_JTAG_SOF_INT interrupt."]
    #[inline(always)]
    pub fn sof(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The interrupt enable bit for the USB_SERIAL_JTAG_SERIAL_OUT_RECV_PKT_INT interrupt."]
    #[inline(always)]
    pub fn serial_out_recv_pkt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The interrupt enable bit for the USB_SERIAL_JTAG_SERIAL_IN_EMPTY_INT interrupt."]
    #[inline(always)]
    pub fn serial_in_empty(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The interrupt enable bit for the USB_SERIAL_JTAG_PID_ERR_INT interrupt."]
    #[inline(always)]
    pub fn pid_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The interrupt enable bit for the USB_SERIAL_JTAG_CRC5_ERR_INT interrupt."]
    #[inline(always)]
    pub fn crc5_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The interrupt enable bit for the USB_SERIAL_JTAG_CRC16_ERR_INT interrupt."]
    #[inline(always)]
    pub fn crc16_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - The interrupt enable bit for the USB_SERIAL_JTAG_STUFF_ERR_INT interrupt."]
    #[inline(always)]
    pub fn stuff_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - The interrupt enable bit for the USB_SERIAL_JTAG_IN_TOKEN_REC_IN_EP1_INT interrupt."]
    #[inline(always)]
    pub fn in_token_rec_in_ep1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - The interrupt enable bit for the USB_SERIAL_JTAG_USB_BUS_RESET_INT interrupt."]
    #[inline(always)]
    pub fn usb_bus_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - The interrupt enable bit for the USB_SERIAL_JTAG_OUT_EP1_ZERO_PAYLOAD_INT interrupt."]
    #[inline(always)]
    pub fn out_ep1_zero_payload(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - The interrupt enable bit for the USB_SERIAL_JTAG_OUT_EP2_ZERO_PAYLOAD_INT interrupt."]
    #[inline(always)]
    pub fn out_ep2_zero_payload(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - The interrupt enable bit for the USB_SERIAL_JTAG_RTS_CHG_INT interrupt."]
    #[inline(always)]
    pub fn rts_chg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - The interrupt enable bit for the USB_SERIAL_JTAG_DTR_CHG_INT interrupt."]
    #[inline(always)]
    pub fn dtr_chg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - The interrupt enable bit for the USB_SERIAL_JTAG_GET_LINE_CODE_INT interrupt."]
    #[inline(always)]
    pub fn get_line_code(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - The interrupt enable bit for the USB_SERIAL_JTAG_SET_LINE_CODE_INT interrupt."]
    #[inline(always)]
    pub fn set_line_code(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The interrupt enable bit for the USB_SERIAL_JTAG_JTAG_IN_FLUSH_INT interrupt."]
    #[inline(always)]
    pub fn jtag_in_flush(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The interrupt enable bit for the USB_SERIAL_JTAG_SOF_INT interrupt."]
    #[inline(always)]
    pub fn sof(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The interrupt enable bit for the USB_SERIAL_JTAG_SERIAL_OUT_RECV_PKT_INT interrupt."]
    #[inline(always)]
    pub fn serial_out_recv_pkt(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The interrupt enable bit for the USB_SERIAL_JTAG_SERIAL_IN_EMPTY_INT interrupt."]
    #[inline(always)]
    pub fn serial_in_empty(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The interrupt enable bit for the USB_SERIAL_JTAG_PID_ERR_INT interrupt."]
    #[inline(always)]
    pub fn pid_err(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The interrupt enable bit for the USB_SERIAL_JTAG_CRC5_ERR_INT interrupt."]
    #[inline(always)]
    pub fn crc5_err(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - The interrupt enable bit for the USB_SERIAL_JTAG_CRC16_ERR_INT interrupt."]
    #[inline(always)]
    pub fn crc16_err(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - The interrupt enable bit for the USB_SERIAL_JTAG_STUFF_ERR_INT interrupt."]
    #[inline(always)]
    pub fn stuff_err(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - The interrupt enable bit for the USB_SERIAL_JTAG_IN_TOKEN_REC_IN_EP1_INT interrupt."]
    #[inline(always)]
    pub fn in_token_rec_in_ep1(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - The interrupt enable bit for the USB_SERIAL_JTAG_USB_BUS_RESET_INT interrupt."]
    #[inline(always)]
    pub fn usb_bus_reset(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - The interrupt enable bit for the USB_SERIAL_JTAG_OUT_EP1_ZERO_PAYLOAD_INT interrupt."]
    #[inline(always)]
    pub fn out_ep1_zero_payload(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - The interrupt enable bit for the USB_SERIAL_JTAG_OUT_EP2_ZERO_PAYLOAD_INT interrupt."]
    #[inline(always)]
    pub fn out_ep2_zero_payload(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - The interrupt enable bit for the USB_SERIAL_JTAG_RTS_CHG_INT interrupt."]
    #[inline(always)]
    pub fn rts_chg(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - The interrupt enable bit for the USB_SERIAL_JTAG_DTR_CHG_INT interrupt."]
    #[inline(always)]
    pub fn dtr_chg(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - The interrupt enable bit for the USB_SERIAL_JTAG_GET_LINE_CODE_INT interrupt."]
    #[inline(always)]
    pub fn get_line_code(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - The interrupt enable bit for the USB_SERIAL_JTAG_SET_LINE_CODE_INT interrupt."]
    #[inline(always)]
    pub fn set_line_code(&mut self) -> crate::BitWriter<'_, INT_ENA_SPEC> {
        <crate::BitWriter<'_, INT_ENA_SPEC>>::new(self, 15)
    }
}
#[doc = "`INT_ENA` register"]
pub struct INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
