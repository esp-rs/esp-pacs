#[doc = "Register `RD_REPEAT_DATA0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Selects RTC watchdog timeout threshold, in unit of slow clock cycle. 0: 40000. 1: 80000. 2: 160000. 3:320000.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WDT_DELAY_SEL {
    #[doc = "0: 40000 slow clock cycles."]
    Cycles40000  = 0,
    #[doc = "1: 80000 slow clock cycles."]
    Cycles80000  = 1,
    #[doc = "2: 160000 slow clock cycles."]
    Cycles160000 = 2,
    #[doc = "3: 320000 slow clock cycles."]
    Cycles320000 = 3,
}
impl From<WDT_DELAY_SEL> for u8 {
    #[inline(always)]
    fn from(variant: WDT_DELAY_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for WDT_DELAY_SEL {
    type Ux = u8;
}
impl crate::IsEnum for WDT_DELAY_SEL {}
impl crate::FieldReader<WDT_DELAY_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> WDT_DELAY_SEL {
        match self.bits {
            0 => WDT_DELAY_SEL::Cycles40000,
            1 => WDT_DELAY_SEL::Cycles80000,
            2 => WDT_DELAY_SEL::Cycles160000,
            3 => WDT_DELAY_SEL::Cycles320000,
            _ => unreachable!(),
        }
    }
    #[doc = "40000 slow clock cycles."]
    #[inline(always)]
    pub fn is_cycles40000(&self) -> bool {
        *self == WDT_DELAY_SEL::Cycles40000
    }
    #[doc = "80000 slow clock cycles."]
    #[inline(always)]
    pub fn is_cycles80000(&self) -> bool {
        *self == WDT_DELAY_SEL::Cycles80000
    }
    #[doc = "160000 slow clock cycles."]
    #[inline(always)]
    pub fn is_cycles160000(&self) -> bool {
        *self == WDT_DELAY_SEL::Cycles160000
    }
    #[doc = "320000 slow clock cycles."]
    #[inline(always)]
    pub fn is_cycles320000(&self) -> bool {
        *self == WDT_DELAY_SEL::Cycles320000
    }
}
#[doc = "Set this bit to disable usb printing.\n\nValue on reset: 0"]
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
    #[doc = "Bits 0:1 - The bit be set to disable software read high/low 128-bit of BLK3."]
    #[inline(always)]
    pub fn rd_dis(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Selects RTC watchdog timeout threshold, in unit of slow clock cycle. 0: 40000. 1: 80000. 2: 160000. 3:320000."]
    #[inline(always)]
    pub fn wdt_delay_sel(&self) -> crate::FieldReader<WDT_DELAY_SEL> {
        <crate::FieldReader<WDT_DELAY_SEL>>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4 - Set this bit to disable pad jtag."]
    #[inline(always)]
    pub fn dis_pad_jtag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The bit be set to disable icache in download mode."]
    #[inline(always)]
    pub fn dis_download_icache(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The bit be set to disable manual encryption."]
    #[inline(always)]
    pub fn dis_download_manual_encrypt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:9 - These bits be set to enable SPI boot encrypt/decrypt. Odd number of 1: enable. even number of 1: disable."]
    #[inline(always)]
    pub fn spi_boot_encrypt_decrypt_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 7) as u8)
    }
    #[doc = "Bit 10 - The bit be set means XTS_AES use the whole 256-bit efuse data in BLOCK3. Otherwise, XTS_AES use 128-bit eFuse data in BLOCK3."]
    #[inline(always)]
    pub fn xts_key_length_256(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:12 - Set this bit to disable usb printing."]
    #[inline(always)]
    pub fn uart_print_control(&self) -> crate::FieldReader<UART_PRINT_CONTROL> {
        <crate::FieldReader<UART_PRINT_CONTROL>>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bit 13 - Set this bit to force ROM code to send a resume command during SPI boot."]
    #[inline(always)]
    pub fn force_send_resume(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Set this bit to disable download mode (boot_mode\\[3:0\\] = 0, 1, 2, 4, 5, 6, 7)."]
    #[inline(always)]
    pub fn dis_download_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - This bit set means disable direct_boot mode."]
    #[inline(always)]
    pub fn dis_direct_boot(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Set this bit to enable secure UART download mode."]
    #[inline(always)]
    pub fn enable_security_download(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:20 - Configures flash waiting time after power-up, in unit of ms. If the value is less than 15, the waiting time is the configurable value. Otherwise, the waiting time is twice the configurable value."]
    #[inline(always)]
    pub fn flash_tpuw(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x0f) as u8)
    }
    #[doc = "Bit 21 - The bit be set to enable secure boot."]
    #[inline(always)]
    pub fn secure_boot_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:31 - Reserved (used for four backups method)."]
    #[inline(always)]
    pub fn rpt4_reserved(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 22) & 0x03ff) as u16)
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
