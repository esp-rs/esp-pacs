#[doc = "Register `USB_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `USB_CONF` writer"]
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
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn usb_vrefh(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn usb_vrefl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn usb_vref_override(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn usb_pad_pull_override(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn usb_dp_pullup(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn usb_dp_pulldown(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn usb_dm_pullup(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn usb_dm_pulldown(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn usb_pullup_value(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn usb_pad_enable_override(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn usb_pad_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn usb_txm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn usb_txp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn usb_tx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn usb_tx_en_override(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn usb_reset_disable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn io_mux_reset_disable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn usb_vrefh(&mut self) -> crate::FieldWriter<'_, USB_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, USB_CONF_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn usb_vrefl(&mut self) -> crate::FieldWriter<'_, USB_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, USB_CONF_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn usb_vref_override(&mut self) -> crate::BitWriter<'_, USB_CONF_SPEC> {
        <crate::BitWriter<'_, USB_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn usb_pad_pull_override(&mut self) -> crate::BitWriter<'_, USB_CONF_SPEC> {
        <crate::BitWriter<'_, USB_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn usb_dp_pullup(&mut self) -> crate::BitWriter<'_, USB_CONF_SPEC> {
        <crate::BitWriter<'_, USB_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn usb_dp_pulldown(&mut self) -> crate::BitWriter<'_, USB_CONF_SPEC> {
        <crate::BitWriter<'_, USB_CONF_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn usb_dm_pullup(&mut self) -> crate::BitWriter<'_, USB_CONF_SPEC> {
        <crate::BitWriter<'_, USB_CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn usb_dm_pulldown(&mut self) -> crate::BitWriter<'_, USB_CONF_SPEC> {
        <crate::BitWriter<'_, USB_CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn usb_pullup_value(&mut self) -> crate::BitWriter<'_, USB_CONF_SPEC> {
        <crate::BitWriter<'_, USB_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn usb_pad_enable_override(&mut self) -> crate::BitWriter<'_, USB_CONF_SPEC> {
        <crate::BitWriter<'_, USB_CONF_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn usb_pad_enable(&mut self) -> crate::BitWriter<'_, USB_CONF_SPEC> {
        <crate::BitWriter<'_, USB_CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn usb_txm(&mut self) -> crate::BitWriter<'_, USB_CONF_SPEC> {
        <crate::BitWriter<'_, USB_CONF_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn usb_txp(&mut self) -> crate::BitWriter<'_, USB_CONF_SPEC> {
        <crate::BitWriter<'_, USB_CONF_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn usb_tx_en(&mut self) -> crate::BitWriter<'_, USB_CONF_SPEC> {
        <crate::BitWriter<'_, USB_CONF_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn usb_tx_en_override(&mut self) -> crate::BitWriter<'_, USB_CONF_SPEC> {
        <crate::BitWriter<'_, USB_CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn usb_reset_disable(&mut self) -> crate::BitWriter<'_, USB_CONF_SPEC> {
        <crate::BitWriter<'_, USB_CONF_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn io_mux_reset_disable(&mut self) -> crate::BitWriter<'_, USB_CONF_SPEC> {
        <crate::BitWriter<'_, USB_CONF_SPEC>>::new(self, 18)
    }
}
#[doc = "`USB_CONF` register"]
pub struct USB_CONF_SPEC;
unsafe impl crate::RegisterSpec for USB_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
