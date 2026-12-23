#[doc = "Register `RD_REPEAT_DATA3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Set the default UARTboot message output mode. 00: Enabled. 01: Enabled when GPIO8 is low at reset. 10: Enabled when GPIO8 is high at reset. 11:disabled.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum UART_PRINT_CONTROL {
    #[doc = "0: Always enable UART boot message printing."]
    ForceEnable  = 0,
    #[doc = "1: Enable UART boot message printing when GPIO8 is low at reset."]
    LowLevel     = 1,
    #[doc = "2: Enable UART boot message printing when GPIO8 is high at reset."]
    HighLevel    = 2,
    #[doc = "3: Disable UART boot message printing."]
    ForceDisable = 3,
}
impl From<UART_PRINT_CONTROL> for u8 {
    #[inline(always)]
    fn from(variant: UART_PRINT_CONTROL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for UART_PRINT_CONTROL {
    type Ux = u8;
}
impl crate::IsEnum for UART_PRINT_CONTROL {}
impl crate::FieldReader<UART_PRINT_CONTROL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> UART_PRINT_CONTROL {
        match self.bits {
            0 => UART_PRINT_CONTROL::ForceEnable,
            1 => UART_PRINT_CONTROL::LowLevel,
            2 => UART_PRINT_CONTROL::HighLevel,
            3 => UART_PRINT_CONTROL::ForceDisable,
            _ => unreachable!(),
        }
    }
    #[doc = "Always enable UART boot message printing."]
    #[inline(always)]
    pub fn is_force_enable(&self) -> bool {
        *self == UART_PRINT_CONTROL::ForceEnable
    }
    #[doc = "Enable UART boot message printing when GPIO8 is low at reset."]
    #[inline(always)]
    pub fn is_low_level(&self) -> bool {
        *self == UART_PRINT_CONTROL::LowLevel
    }
    #[doc = "Enable UART boot message printing when GPIO8 is high at reset."]
    #[inline(always)]
    pub fn is_high_level(&self) -> bool {
        *self == UART_PRINT_CONTROL::HighLevel
    }
    #[doc = "Disable UART boot message printing."]
    #[inline(always)]
    pub fn is_force_disable(&self) -> bool {
        *self == UART_PRINT_CONTROL::ForceDisable
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Set this bit to disable download mode (boot_mode\\[3:0\\] = 0, 1, 2, 3, 6, 7)."]
    #[inline(always)]
    pub fn dis_download_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to disable Legacy SPI boot mode (boot_mode\\[3:0\\] = 4)."]
    #[inline(always)]
    pub fn dis_legacy_spi_boot(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Selectes the default UART print channel. 0: UART0. 1: UART1."]
    #[inline(always)]
    pub fn uart_print_channel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set ECC mode in ROM, 0: ROM would Enable Flash ECC 16to18 byte mode. 1:ROM would use 16to17 byte mode."]
    #[inline(always)]
    pub fn flash_ecc_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to disable UART download mode through USB."]
    #[inline(always)]
    pub fn dis_usb_download_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Set this bit to enable secure UART download mode."]
    #[inline(always)]
    pub fn enable_security_download(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:7 - Set the default UARTboot message output mode. 00: Enabled. 01: Enabled when GPIO8 is low at reset. 10: Enabled when GPIO8 is high at reset. 11:disabled."]
    #[inline(always)]
    pub fn uart_print_control(&self) -> crate::FieldReader<UART_PRINT_CONTROL> {
        <crate::FieldReader<UART_PRINT_CONTROL>>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bit 8 - GPIO33-GPIO37 power supply selection in ROM code. 0: VDD3P3_CPU. 1: VDD_SPI."]
    #[inline(always)]
    pub fn pin_power_selection(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Set the maximum lines of SPI flash. 0: four lines. 1: eight lines."]
    #[inline(always)]
    pub fn flash_type(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:11 - Set Flash page size."]
    #[inline(always)]
    pub fn flash_page_size(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bit 12 - Set 1 to enable ECC for flash boot."]
    #[inline(always)]
    pub fn flash_ecc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Set this bit to force ROM code to send a resume command during SPI boot."]
    #[inline(always)]
    pub fn force_send_resume(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:29 - Secure version (used by ESP-IDF anti-rollback feature)."]
    #[inline(always)]
    pub fn secure_version(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 14) & 0xffff) as u16)
    }
    #[doc = "Bits 30:31 - Reserved (used for four backups method)."]
    #[inline(always)]
    pub fn rpt4_reserved1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
#[doc = "`RD_REPEAT_DATA3` register"]
pub struct RD_REPEAT_DATA3_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
