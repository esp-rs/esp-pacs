#[doc = "Register `RD_REPEAT_DATA_ERR0` reader"]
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
    #[doc = "Bits 0:6 - Represents the programming error of EFUSE_RD_DIS"]
    #[inline(always)]
    pub fn rd_dis_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bit 10 - Represents the programming error of EFUSE_DIS_USB_JTAG"]
    #[inline(always)]
    pub fn dis_usb_jtag_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Represents the programming error of EFUSE_DIS_USB_SERIAL_JTAG"]
    #[inline(always)]
    pub fn dis_usb_serial_jtag_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Represents the programming error of EFUSE_DIS_FORCE_DOWNLOAD"]
    #[inline(always)]
    pub fn dis_force_download_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Represents the programming error of EFUSE_SPI_DOWNLOAD_MSPI_DIS"]
    #[inline(always)]
    pub fn spi_download_mspi_dis_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Represents the programming error of EFUSE_DIS_TWAI"]
    #[inline(always)]
    pub fn dis_twai_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Represents the programming error of EFUSE_JTAG_SEL_ENABLE"]
    #[inline(always)]
    pub fn jtag_sel_enable_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:18 - Represents the programming error of EFUSE_SOFT_DIS_JTAG"]
    #[inline(always)]
    pub fn soft_dis_jtag_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 19 - Represents the programming error of EFUSE_DIS_PAD_JTAG"]
    #[inline(always)]
    pub fn dis_pad_jtag_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Represents the programming error of EFUSE_DIS_DOWNLOAD_MANUAL_ENCRYPT"]
    #[inline(always)]
    pub fn dis_download_manual_encrypt_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 22 - Represents the programming error of EFUSE_DIS_WIFI6"]
    #[inline(always)]
    pub fn dis_wifi6_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 23:27 - Represents the programming error of EFUSE_HUK_GEN_STATE"]
    #[inline(always)]
    pub fn huk_gen_state_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0x1f) as u8)
    }
}
#[doc = "`RD_REPEAT_DATA_ERR0` register"]
pub struct RD_REPEAT_DATA_ERR0_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA_ERR0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
