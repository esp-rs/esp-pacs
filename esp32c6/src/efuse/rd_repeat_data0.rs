#[doc = "Register `RD_REPEAT_DATA0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:6 - Represents whether reading of individual eFuse block(block4~block10) is disabled or enabled. 1: disabled. 0: enabled."]
    #[inline(always)]
    pub fn rd_dis(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bit 7 - Represents whether pad of uart and sdio is swapped or not. 1: swapped. 0: not swapped."]
    #[inline(always)]
    pub fn swap_uart_sdio_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Represents whether icache is disabled or enabled. 1: disabled. 0: enabled."]
    #[inline(always)]
    pub fn dis_icache(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Represents whether the function of usb switch to jtag is disabled or enabled. 1: disabled. 0: enabled."]
    #[inline(always)]
    pub fn dis_usb_jtag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Represents whether icache is disabled or enabled in Download mode. 1: disabled. 0: enabled."]
    #[inline(always)]
    pub fn dis_download_icache(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Represents whether USB-Serial-JTAG is disabled or enabled. 1: disabled. 0: enabled."]
    #[inline(always)]
    pub fn dis_usb_serial_jtag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Represents whether the function that forces chip into download mode is disabled or enabled. 1: disabled. 0: enabled."]
    #[inline(always)]
    pub fn dis_force_download(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Represents whether SPI0 controller during boot_mode_download is disabled or enabled. 1: disabled. 0: enabled."]
    #[inline(always)]
    pub fn spi_download_mspi_dis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Represents whether TWAI function is disabled or enabled. 1: disabled. 0: enabled."]
    #[inline(always)]
    pub fn dis_can(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Represents whether the selection between usb_to_jtag and pad_to_jtag through strapping gpio15 when both EFUSE_DIS_PAD_JTAG and EFUSE_DIS_USB_JTAG are equal to 0 is enabled or disabled. 1: enabled. 0: disabled."]
    #[inline(always)]
    pub fn jtag_sel_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:18 - Represents whether JTAG is disabled in soft way. Odd number: disabled. Even number: enabled."]
    #[inline(always)]
    pub fn soft_dis_jtag(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 19 - Represents whether JTAG is disabled in the hard way(permanently). 1: disabled. 0: enabled."]
    #[inline(always)]
    pub fn dis_pad_jtag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Represents whether flash encrypt function is disabled or enabled(except in SPI boot mode). 1: disabled. 0: enabled."]
    #[inline(always)]
    pub fn dis_download_manual_encrypt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 21:22 - Represents the single-end input threhold vrefh, 1.76 V to 2 V with step of 80 mV."]
    #[inline(always)]
    pub fn usb_drefh(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 3) as u8)
    }
    #[doc = "Bits 23:24 - Represents the single-end input threhold vrefl, 1.76 V to 2 V with step of 80 mV."]
    #[inline(always)]
    pub fn usb_drefl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 3) as u8)
    }
    #[doc = "Bit 25 - Represents whether the D+ and D- pins is exchanged. 1: exchanged. 0: not exchanged."]
    #[inline(always)]
    pub fn usb_exchg_pins(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Represents whether vdd spi pin is functioned as gpio. 1: functioned. 0: not functioned."]
    #[inline(always)]
    pub fn vdd_spi_as_gpio(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 27:28 - Reserved."]
    #[inline(always)]
    pub fn rpt4_reserved0_2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bit 29 - Reserved."]
    #[inline(always)]
    pub fn rpt4_reserved0_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bits 30:31 - Reserved."]
    #[inline(always)]
    pub fn rpt4_reserved0_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
#[doc = "`RD_REPEAT_DATA0` register"]
pub struct RD_REPEAT_DATA0_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
