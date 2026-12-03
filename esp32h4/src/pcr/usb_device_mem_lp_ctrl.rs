#[doc = "Register `USB_DEVICE_MEM_LP_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `USB_DEVICE_MEM_LP_CTRL` writer"]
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
    #[doc = "Bits 0:1 - Configures usb_device memory low power mode in low power stage.\\\\ 0(default): deep sleep\\\\ 1: light sleep\\\\ 2: shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn usb_device_mem_lp_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Set this bit to power down usb_device memory."]
    #[inline(always)]
    pub fn usb_device_mem_lp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to force software control usb_device memory, disbale hardware control."]
    #[inline(always)]
    pub fn usb_device_mem_force_ctrl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures usb_device memory low power mode in low power stage.\\\\ 0(default): deep sleep\\\\ 1: light sleep\\\\ 2: shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn usb_device_mem_lp_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, USB_DEVICE_MEM_LP_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, USB_DEVICE_MEM_LP_CTRL_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - Set this bit to power down usb_device memory."]
    #[inline(always)]
    pub fn usb_device_mem_lp_en(&mut self) -> crate::BitWriter<'_, USB_DEVICE_MEM_LP_CTRL_SPEC> {
        <crate::BitWriter<'_, USB_DEVICE_MEM_LP_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to force software control usb_device memory, disbale hardware control."]
    #[inline(always)]
    pub fn usb_device_mem_force_ctrl(
        &mut self,
    ) -> crate::BitWriter<'_, USB_DEVICE_MEM_LP_CTRL_SPEC> {
        <crate::BitWriter<'_, USB_DEVICE_MEM_LP_CTRL_SPEC>>::new(self, 3)
    }
}
#[doc = "`USB_DEVICE_MEM_LP_CTRL` register"]
pub struct USB_DEVICE_MEM_LP_CTRL_SPEC;
unsafe impl crate::RegisterSpec for USB_DEVICE_MEM_LP_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
