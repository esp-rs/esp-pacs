#[doc = "Register `RD_MAC_SYS3` reader"]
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
    #[doc = "Bits 0:3 - Use to configure charge pump voltage gain"]
    #[inline(always)]
    pub fn pump_drv(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:5 - Represents the threshold level of the RTC watchdog STG0 timeout.\\\\ 0: Original threshold configuration value of STG0 *2 \\\\1: Original threshold configuration value of STG0 *4 \\\\2: Original threshold configuration value of STG0 *8 \\\\3: Original threshold configuration value of STG0 *16 \\\\"]
    #[inline(always)]
    pub fn wdt_delay_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 6 - Represents whether the hysteresis function of corresponding PAD is enabled.\\\\ 1: enabled\\\\ 0:disabled\\\\"]
    #[inline(always)]
    pub fn hys_en_pad(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Represents whether to trigger reset or charge pump when PVT power glitch happened.\\\\1:Trigger charge pump. \\\\0:Trigger reset"]
    #[inline(always)]
    pub fn pvt_glitch_charge_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 9:16 - Represents configuration of FLASH LDO mode and voltage.\\\\"]
    #[inline(always)]
    pub fn vdd_spi_ldo_adjust(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0xff) as u8)
    }
    #[doc = "Bit 17 - Represents which flash ldo be select:\\\\ 1: FLASH LDO 1P2\\\\ 0 : FLASH LDO 1P8\\\\"]
    #[inline(always)]
    pub fn flash_ldo_power_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:31 - Represents the first 14-bit of zeroth part of system data."]
    #[inline(always)]
    pub fn sys_data_part0_0(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 18) & 0x3fff) as u16)
    }
}
#[doc = "`RD_MAC_SYS3` register"]
pub struct RD_MAC_SYS3_SPEC;
unsafe impl crate::RegisterSpec for RD_MAC_SYS3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
