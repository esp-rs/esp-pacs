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
    #[doc = "Bit 7 - Represents the programming error of EFUSE_DIS_USB_JTAG"]
    #[inline(always)]
    pub fn dis_usb_jtag_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Represents the programming error of EFUSE_DIS_USB_SERIAL_JTAG"]
    #[inline(always)]
    pub fn dis_usb_serial_jtag_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Represents the programming error of EFUSE_DIS_FORCE_DOWNLOAD"]
    #[inline(always)]
    pub fn dis_force_download_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Represents the programming error of EFUSE_SPI_DOWNLOAD_MSPI_DIS"]
    #[inline(always)]
    pub fn spi_download_mspi_dis_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Represents the programming error of EFUSE_DIS_TWAI"]
    #[inline(always)]
    pub fn dis_twai_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Represents the programming error of EFUSE_JTAG_SEL_ENABLE"]
    #[inline(always)]
    pub fn jtag_sel_enable_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Represents the programming error of EFUSE_DIS_PAD_JTAG"]
    #[inline(always)]
    pub fn dis_pad_jtag_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Represents the programming error of EFUSE_DIS_DOWNLOAD_MANUAL_ENCRYPT"]
    #[inline(always)]
    pub fn dis_download_manual_encrypt_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 18 - Represents the programming error of EFUSE_PVT_GLITCH_EN"]
    #[inline(always)]
    pub fn pvt_glitch_en_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 20:21 - Represents the programming error of EFUSE_PVT_GLITCH_MODE"]
    #[inline(always)]
    pub fn pvt_glitch_mode_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - Represents the programming error of EFUSE_DIS_CORE1"]
    #[inline(always)]
    pub fn dis_core1_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 23:25 - Represents the programming error of EFUSE_SPI_BOOT_CRYPT_CNT"]
    #[inline(always)]
    pub fn spi_boot_crypt_cnt_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 7) as u8)
    }
    #[doc = "Bit 26 - Represents the programming error of EFUSE_SECURE_BOOT_KEY_REVOKE0"]
    #[inline(always)]
    pub fn secure_boot_key_revoke0_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Represents the programming error of EFUSE_SECURE_BOOT_KEY_REVOKE1"]
    #[inline(always)]
    pub fn secure_boot_key_revoke1_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Represents the programming error of EFUSE_SECURE_BOOT_KEY_REVOKE2"]
    #[inline(always)]
    pub fn secure_boot_key_revoke2_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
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
