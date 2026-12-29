#[doc = "Register `WDTCONFIG0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `WDTCONFIG0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configure the timeout action of stage3.\\\\0: No operation \\\\1:Generate interrupt \\\\2 :Generate HP CPU reset \\\\3:Generate HP core reset \\\\4 :Generate system reset.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WDT_STAGE_ACTION {
    #[doc = "0: Disabled."]
    Off         = 0,
    #[doc = "1: Trigger an interrupt."]
    Interrupt   = 1,
    #[doc = "2: Reset CPU."]
    ResetCpu    = 2,
    #[doc = "3: Reset main system (TRM: core reset, excluding RTC/LP)."]
    ResetSystem = 3,
    #[doc = "4: Reset full system including RTC/LP (TRM: system reset)."]
    ResetRtc    = 4,
}
impl From<WDT_STAGE_ACTION> for u8 {
    #[inline(always)]
    fn from(variant: WDT_STAGE_ACTION) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for WDT_STAGE_ACTION {
    type Ux = u8;
}
impl crate::IsEnum for WDT_STAGE_ACTION {}
impl crate::FieldReader<WDT_STAGE_ACTION> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<WDT_STAGE_ACTION> {
        match self.bits {
            0 => Some(WDT_STAGE_ACTION::Off),
            1 => Some(WDT_STAGE_ACTION::Interrupt),
            2 => Some(WDT_STAGE_ACTION::ResetCpu),
            3 => Some(WDT_STAGE_ACTION::ResetSystem),
            4 => Some(WDT_STAGE_ACTION::ResetRtc),
            _ => None,
        }
    }
    #[doc = "Disabled."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == WDT_STAGE_ACTION::Off
    }
    #[doc = "Trigger an interrupt."]
    #[inline(always)]
    pub fn is_interrupt(&self) -> bool {
        *self == WDT_STAGE_ACTION::Interrupt
    }
    #[doc = "Reset CPU."]
    #[inline(always)]
    pub fn is_reset_cpu(&self) -> bool {
        *self == WDT_STAGE_ACTION::ResetCpu
    }
    #[doc = "Reset main system (TRM: core reset, excluding RTC/LP)."]
    #[inline(always)]
    pub fn is_reset_system(&self) -> bool {
        *self == WDT_STAGE_ACTION::ResetSystem
    }
    #[doc = "Reset full system including RTC/LP (TRM: system reset)."]
    #[inline(always)]
    pub fn is_reset_rtc(&self) -> bool {
        *self == WDT_STAGE_ACTION::ResetRtc
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, WDT_STAGE_ACTION>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Disabled."]
    #[inline(always)]
    pub fn off(self) -> &'a mut REG::W {
        self.variant(WDT_STAGE_ACTION::Off)
    }
    #[doc = "Trigger an interrupt."]
    #[inline(always)]
    pub fn interrupt(self) -> &'a mut REG::W {
        self.variant(WDT_STAGE_ACTION::Interrupt)
    }
    #[doc = "Reset CPU."]
    #[inline(always)]
    pub fn reset_cpu(self) -> &'a mut REG::W {
        self.variant(WDT_STAGE_ACTION::ResetCpu)
    }
    #[doc = "Reset main system (TRM: core reset, excluding RTC/LP)."]
    #[inline(always)]
    pub fn reset_system(self) -> &'a mut REG::W {
        self.variant(WDT_STAGE_ACTION::ResetSystem)
    }
    #[doc = "Reset full system including RTC/LP (TRM: system reset)."]
    #[inline(always)]
    pub fn reset_rtc(self) -> &'a mut REG::W {
        self.variant(WDT_STAGE_ACTION::ResetRtc)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn wdt_chip_reset_width(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn wdt_chip_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configure whether or not pause RWDT when chip is in sleep mode.\\\\0:Enable \\\\1:Disable"]
    #[inline(always)]
    pub fn wdt_pause_in_slp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Configure whether or not to enable RWDT to reset CPU.\\\\0:Disable \\\\1:Enable"]
    #[inline(always)]
    pub fn wdt_appcpu_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - need_des"]
    #[inline(always)]
    pub fn wdt_procpu_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Configure whether or not enable RWDT when chip is in SPI boot mode.\\\\0:Disable \\\\1:Enable"]
    #[inline(always)]
    pub fn wdt_flashboot_mod_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 13:15 - Configure the HP core reset time.\\\\Measurement unit: LP\\_DYN\\_FAST\\_CLK"]
    #[inline(always)]
    pub fn wdt_sys_reset_length(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 7) as u8)
    }
    #[doc = "Bits 16:18 - Configure the HP CPU reset time.\\\\Measurement unit: LP\\_DYN\\_FAST\\_CLK"]
    #[inline(always)]
    pub fn wdt_cpu_reset_length(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 19:21 - Configure the timeout action of stage3.\\\\0: No operation \\\\1:Generate interrupt \\\\2 :Generate HP CPU reset \\\\3:Generate HP core reset \\\\4 :Generate system reset."]
    #[inline(always)]
    pub fn wdt_stg3(&self) -> crate::FieldReader<WDT_STAGE_ACTION> {
        <crate::FieldReader<WDT_STAGE_ACTION>>::new(((self.bits >> 19) & 7) as u8)
    }
    #[doc = "Bits 22:24 - Configure the timeout action of stage2.\\\\0: No operation \\\\1:Generate interrupt \\\\2 :Generate HP CPU reset \\\\3:Generate HP core reset \\\\4 :Generate system reset."]
    #[inline(always)]
    pub fn wdt_stg2(&self) -> crate::FieldReader<WDT_STAGE_ACTION> {
        <crate::FieldReader<WDT_STAGE_ACTION>>::new(((self.bits >> 22) & 7) as u8)
    }
    #[doc = "Bits 25:27 - Configure the timeout action of stage1.\\\\0: No operation \\\\1:Generate interrupt \\\\2 :Generate HP CPU reset \\\\3:Generate HP core reset \\\\4 :Generate system reset."]
    #[inline(always)]
    pub fn wdt_stg1(&self) -> crate::FieldReader<WDT_STAGE_ACTION> {
        <crate::FieldReader<WDT_STAGE_ACTION>>::new(((self.bits >> 25) & 7) as u8)
    }
    #[doc = "Bits 28:30 - Configure the timeout action of stage0.\\\\0: No operation \\\\1:Generate interrupt \\\\2 :Generate HP CPU reset \\\\3:Generate HP core reset \\\\4 :Generate system reset."]
    #[inline(always)]
    pub fn wdt_stg0(&self) -> crate::FieldReader<WDT_STAGE_ACTION> {
        <crate::FieldReader<WDT_STAGE_ACTION>>::new(((self.bits >> 28) & 7) as u8)
    }
    #[doc = "Bit 31 - Configure whether or not to enable RWDT.\\\\0:Disable \\\\1:Enable"]
    #[inline(always)]
    pub fn wdt_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn wdt_chip_reset_width(&mut self) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 8> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn wdt_chip_reset_en(&mut self) -> crate::BitWriter<'_, WDTCONFIG0_SPEC> {
        <crate::BitWriter<'_, WDTCONFIG0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configure whether or not pause RWDT when chip is in sleep mode.\\\\0:Enable \\\\1:Disable"]
    #[inline(always)]
    pub fn wdt_pause_in_slp(&mut self) -> crate::BitWriter<'_, WDTCONFIG0_SPEC> {
        <crate::BitWriter<'_, WDTCONFIG0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configure whether or not to enable RWDT to reset CPU.\\\\0:Disable \\\\1:Enable"]
    #[inline(always)]
    pub fn wdt_appcpu_reset_en(&mut self) -> crate::BitWriter<'_, WDTCONFIG0_SPEC> {
        <crate::BitWriter<'_, WDTCONFIG0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - need_des"]
    #[inline(always)]
    pub fn wdt_procpu_reset_en(&mut self) -> crate::BitWriter<'_, WDTCONFIG0_SPEC> {
        <crate::BitWriter<'_, WDTCONFIG0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configure whether or not enable RWDT when chip is in SPI boot mode.\\\\0:Disable \\\\1:Enable"]
    #[inline(always)]
    pub fn wdt_flashboot_mod_en(&mut self) -> crate::BitWriter<'_, WDTCONFIG0_SPEC> {
        <crate::BitWriter<'_, WDTCONFIG0_SPEC>>::new(self, 12)
    }
    #[doc = "Bits 13:15 - Configure the HP core reset time.\\\\Measurement unit: LP\\_DYN\\_FAST\\_CLK"]
    #[inline(always)]
    pub fn wdt_sys_reset_length(&mut self) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3>>::new(self, 13)
    }
    #[doc = "Bits 16:18 - Configure the HP CPU reset time.\\\\Measurement unit: LP\\_DYN\\_FAST\\_CLK"]
    #[inline(always)]
    pub fn wdt_cpu_reset_length(&mut self) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3>>::new(self, 16)
    }
    #[doc = "Bits 19:21 - Configure the timeout action of stage3.\\\\0: No operation \\\\1:Generate interrupt \\\\2 :Generate HP CPU reset \\\\3:Generate HP core reset \\\\4 :Generate system reset."]
    #[inline(always)]
    pub fn wdt_stg3(&mut self) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3, WDT_STAGE_ACTION> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3, WDT_STAGE_ACTION>>::new(self, 19)
    }
    #[doc = "Bits 22:24 - Configure the timeout action of stage2.\\\\0: No operation \\\\1:Generate interrupt \\\\2 :Generate HP CPU reset \\\\3:Generate HP core reset \\\\4 :Generate system reset."]
    #[inline(always)]
    pub fn wdt_stg2(&mut self) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3, WDT_STAGE_ACTION> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3, WDT_STAGE_ACTION>>::new(self, 22)
    }
    #[doc = "Bits 25:27 - Configure the timeout action of stage1.\\\\0: No operation \\\\1:Generate interrupt \\\\2 :Generate HP CPU reset \\\\3:Generate HP core reset \\\\4 :Generate system reset."]
    #[inline(always)]
    pub fn wdt_stg1(&mut self) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3, WDT_STAGE_ACTION> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3, WDT_STAGE_ACTION>>::new(self, 25)
    }
    #[doc = "Bits 28:30 - Configure the timeout action of stage0.\\\\0: No operation \\\\1:Generate interrupt \\\\2 :Generate HP CPU reset \\\\3:Generate HP core reset \\\\4 :Generate system reset."]
    #[inline(always)]
    pub fn wdt_stg0(&mut self) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3, WDT_STAGE_ACTION> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3, WDT_STAGE_ACTION>>::new(self, 28)
    }
    #[doc = "Bit 31 - Configure whether or not to enable RWDT.\\\\0:Disable \\\\1:Enable"]
    #[inline(always)]
    pub fn wdt_en(&mut self) -> crate::BitWriter<'_, WDTCONFIG0_SPEC> {
        <crate::BitWriter<'_, WDTCONFIG0_SPEC>>::new(self, 31)
    }
}
#[doc = "`WDTCONFIG0` register"]
pub struct WDTCONFIG0_SPEC;
unsafe impl crate::RegisterSpec for WDTCONFIG0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_3214;
}
