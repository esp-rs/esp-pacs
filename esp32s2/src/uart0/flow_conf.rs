#[doc = "Register `FLOW_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FLOW_CONF` writer"]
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
    #[doc = "Bit 0 - Set this bit to enable software flow control. When UART receives flow control characters XON or XOFF, which can be configured by UART_XON_CHAR or UART_XOFF_CHAR respectively, UART_SW_XON_INT or UART_SW_XOFF_INT interrupts can be triggered if enabled."]
    #[inline(always)]
    pub fn sw_flow_con_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to remove flow control characters from the received data."]
    #[inline(always)]
    pub fn xonoff_del(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to force the transmitter to send data."]
    #[inline(always)]
    pub fn force_xon(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to stop the transmitter from sending data."]
    #[inline(always)]
    pub fn force_xoff(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to send an XON character. This bit is cleared by hardware automatically."]
    #[inline(always)]
    pub fn send_xon(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Set this bit to send an XOFF character. This bit is cleared by hardware automatically."]
    #[inline(always)]
    pub fn send_xoff(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to enable software flow control. When UART receives flow control characters XON or XOFF, which can be configured by UART_XON_CHAR or UART_XOFF_CHAR respectively, UART_SW_XON_INT or UART_SW_XOFF_INT interrupts can be triggered if enabled."]
    #[inline(always)]
    pub fn sw_flow_con_en(&mut self) -> crate::BitWriter<'_, FLOW_CONF_SPEC> {
        <crate::BitWriter<'_, FLOW_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to remove flow control characters from the received data."]
    #[inline(always)]
    pub fn xonoff_del(&mut self) -> crate::BitWriter<'_, FLOW_CONF_SPEC> {
        <crate::BitWriter<'_, FLOW_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to force the transmitter to send data."]
    #[inline(always)]
    pub fn force_xon(&mut self) -> crate::BitWriter<'_, FLOW_CONF_SPEC> {
        <crate::BitWriter<'_, FLOW_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to stop the transmitter from sending data."]
    #[inline(always)]
    pub fn force_xoff(&mut self) -> crate::BitWriter<'_, FLOW_CONF_SPEC> {
        <crate::BitWriter<'_, FLOW_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to send an XON character. This bit is cleared by hardware automatically."]
    #[inline(always)]
    pub fn send_xon(&mut self) -> crate::BitWriter<'_, FLOW_CONF_SPEC> {
        <crate::BitWriter<'_, FLOW_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set this bit to send an XOFF character. This bit is cleared by hardware automatically."]
    #[inline(always)]
    pub fn send_xoff(&mut self) -> crate::BitWriter<'_, FLOW_CONF_SPEC> {
        <crate::BitWriter<'_, FLOW_CONF_SPEC>>::new(self, 5)
    }
}
#[doc = "`FLOW_CONF` register"]
pub struct FLOW_CONF_SPEC;
unsafe impl crate::RegisterSpec for FLOW_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
