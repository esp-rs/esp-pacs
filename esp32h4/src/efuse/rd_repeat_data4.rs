#[doc = "Register `RD_REPEAT_DATA4` reader"]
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
    #[doc = "Bits 0:1 - Represents the single-end input threhold vrefh of USB_SERIAL_JTAG PHY, 1.76 V to 2 V with step of 80 mV."]
    #[inline(always)]
    pub fn usb_drefh(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Represents the single-end input threhold vrefl of USB_SERIAL_JTAG PHY, 1.76 V to 2 V with step of 80 mV."]
    #[inline(always)]
    pub fn usb_drefl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Represents the single-end input threhold vrefh of USB_OTG_FS PHY, 1.76 V to 2 V with step of 80 mV."]
    #[inline(always)]
    pub fn usb_otg_fs_drefh(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Represents the single-end input threhold vrefl of USB_OTG_FS PHY, 1.76 V to 2 V with step of 80 mV."]
    #[inline(always)]
    pub fn usb_otg_fs_drefl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bit 8 - Represents whether the D+ and D- pins of USB_SERIAL_JTAG PHY is exchanged.\\\\ 1: exchanged\\\\ 0: not exchanged\\\\"]
    #[inline(always)]
    pub fn usb_exchg_pins(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Represents whether the D+ and D- pins of USB_OTG_FS PHY is exchanged.\\\\ 1: exchanged\\\\ 0: not exchanged\\\\"]
    #[inline(always)]
    pub fn usb_otg_fs_exchg_pins(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Represents whether to exchange the USB_SERIAL_JTAG PHY with USB_OTG_FS PHY. \\\\ 1: exchanged. \\\\ 0: not exchanged."]
    #[inline(always)]
    pub fn usb_phy_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:13 - Represents whether JTAG is disabled in soft way.\\\\ Odd number: disabled\\\\ Even number: enabled\\\\"]
    #[inline(always)]
    pub fn soft_dis_jtag(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 7) as u8)
    }
    #[doc = "Bits 14:21 - Represents configuration of IO LDO mode and voltage.\\\\"]
    #[inline(always)]
    pub fn io_ldo_adjust(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0xff) as u8)
    }
    #[doc = "Bit 22 - Represents select IO LDO voltage to 1.8V or 3.3V.\\\\ 1: 1.8V\\\\ 0: 3.3V\\\\"]
    #[inline(always)]
    pub fn io_ldo_1p8(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Represents whether change DCDC to CCM mode"]
    #[inline(always)]
    pub fn dcdc_ccm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
}
#[doc = "`RD_REPEAT_DATA4` register"]
pub struct RD_REPEAT_DATA4_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA4_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
