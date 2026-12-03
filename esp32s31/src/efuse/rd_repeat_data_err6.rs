#[doc = "Register `RD_REPEAT_DATA_ERR6` reader"]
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
    #[doc = "Bits 0:2 - Represents the programming error of EFUSE_RMA_SESSION_COUNTER"]
    #[inline(always)]
    pub fn rma_session_counter_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:4 - Represents the programming error of EFUSE_RMA_NONCE_ENA"]
    #[inline(always)]
    pub fn rma_nonce_ena_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 5 - Represents the programming error of EFUSE_RMA_CHIP_INFO_SOURCE"]
    #[inline(always)]
    pub fn rma_chip_info_source_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Represents the programming error of EFUSE_RMA_DISABLE_FAST_VEF"]
    #[inline(always)]
    pub fn rma_disable_fast_vef_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Represents the programming error of EFUSE_PVT_0_GLITCH_EN"]
    #[inline(always)]
    pub fn pvt_0_glitch_en_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:9 - Represents the programming error of EFUSE_PVT_0_GLITCH_MODE"]
    #[inline(always)]
    pub fn pvt_0_glitch_mode_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10 - Represents the programming error of EFUSE_PVT_1_GLITCH_EN"]
    #[inline(always)]
    pub fn pvt_1_glitch_en_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:12 - Represents the programming error of EFUSE_PVT_1_GLITCH_MODE"]
    #[inline(always)]
    pub fn pvt_1_glitch_mode_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bit 13 - Represents the programming error of EFUSE_PMU_FLASH_POWER_SEL"]
    #[inline(always)]
    pub fn pmu_flash_power_sel_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Represents the programming error of EFUSE_PMU_FLASH_POWER_SEL_EN"]
    #[inline(always)]
    pub fn pmu_flash_power_sel_en_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 15:18 - Represents the programming error of EFUSE_POWER_GLITCH_EN"]
    #[inline(always)]
    pub fn power_glitch_en_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 0x0f) as u8)
    }
    #[doc = "Bit 19 - Represents the programming error of EFUSE_ENA_XTS_SHADOW"]
    #[inline(always)]
    pub fn ena_xts_shadow_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Represents the programming error of EFUSE_ENA_SPI_BOOT_CRYPT_SCRAMBLER"]
    #[inline(always)]
    pub fn ena_spi_boot_crypt_scrambler_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Represents the programming error of EFUSE_RE_ENABLE_JTAG_SOURCE"]
    #[inline(always)]
    pub fn re_enable_jtag_source_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
}
#[doc = "`RD_REPEAT_DATA_ERR6` register"]
pub struct RD_REPEAT_DATA_ERR6_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA_ERR6_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
