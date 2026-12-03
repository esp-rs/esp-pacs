#[doc = "Register `RD_REPEAT_DATA0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RD_REPEAT_DATA0` writer"]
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
    #[doc = "Bits 0:6 - Represents whether reading of individual eFuse block(block4~block9) is disabled or enabled.\\\\ 1: disabled\\\\ 0: enabled\\\\"]
    #[inline(always)]
    pub fn rd_dis(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:9"]
    #[inline(always)]
    pub fn rd_reserve_0_39(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 7) as u8)
    }
    #[doc = "Bit 10 - Represents whether the function of usb switch to jtag is disabled or enabled.\\\\ 1: disabled\\\\ 0: enabled\\\\"]
    #[inline(always)]
    pub fn dis_usb_jtag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Represents whether USB-Serial-JTAG is disabled or enabled.\\\\ 1: disabled\\\\ 0: enabled\\\\"]
    #[inline(always)]
    pub fn dis_usb_serial_jtag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Represents whether the function that forces chip into download mode is disabled or enabled.\\\\ 1: disabled\\\\ 0: enabled\\\\"]
    #[inline(always)]
    pub fn dis_force_download(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Represents whether SPI0 controller during boot_mode_download is disabled or enabled.\\\\ 1: disabled\\\\ 0: enabled\\\\"]
    #[inline(always)]
    pub fn spi_download_mspi_dis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Represents whether TWAI function is disabled or enabled.\\\\ 1: disabled\\\\ 0: enabled\\\\"]
    #[inline(always)]
    pub fn dis_twai(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Represents whether the selection between usb_to_jtag and pad_to_jtag through strapping gpio15 when both EFUSE_DIS_PAD_JTAG and EFUSE_DIS_USB_JTAG are equal to 0 is enabled or disabled.\\\\ 1: enabled\\\\ 0: disabled\\\\"]
    #[inline(always)]
    pub fn jtag_sel_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:18 - Represents whether JTAG is disabled in soft way.\\\\ Odd number: disabled\\\\ Even number: enabled\\\\"]
    #[inline(always)]
    pub fn soft_dis_jtag(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 19 - Represents whether JTAG is disabled in the hard way(permanently).\\\\ 1: disabled\\\\ 0: enabled\\\\"]
    #[inline(always)]
    pub fn dis_pad_jtag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Represents whether flash encrypt function is disabled or enabled(except in SPI boot mode).\\\\ 1: disabled\\\\ 0: enabled\\\\"]
    #[inline(always)]
    pub fn dis_download_manual_encrypt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn rd_reserve_0_53(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Represents thether the WIFI6 feature is enable or disabled. 1: WIFI6 is disable, 0: WIFI6 is enabled."]
    #[inline(always)]
    pub fn dis_wifi6(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 23:27 - Represents the control of validation of HUK generate mode. Odd of 1 is invalid, even of 1 is valid."]
    #[inline(always)]
    pub fn huk_gen_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0x1f) as u8)
    }
    #[doc = "Bits 28:31"]
    #[inline(always)]
    pub fn rd_reserve_0_60(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 7:9"]
    #[inline(always)]
    pub fn rd_reserve_0_39(&mut self) -> crate::FieldWriter<'_, RD_REPEAT_DATA0_SPEC, 3> {
        <crate::FieldWriter<'_, RD_REPEAT_DATA0_SPEC, 3>>::new(self, 7)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn rd_reserve_0_53(&mut self) -> crate::BitWriter<'_, RD_REPEAT_DATA0_SPEC> {
        <crate::BitWriter<'_, RD_REPEAT_DATA0_SPEC>>::new(self, 21)
    }
    #[doc = "Bits 28:31"]
    #[inline(always)]
    pub fn rd_reserve_0_60(&mut self) -> crate::FieldWriter<'_, RD_REPEAT_DATA0_SPEC, 4> {
        <crate::FieldWriter<'_, RD_REPEAT_DATA0_SPEC, 4>>::new(self, 28)
    }
}
#[doc = "`RD_REPEAT_DATA0` register"]
pub struct RD_REPEAT_DATA0_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
