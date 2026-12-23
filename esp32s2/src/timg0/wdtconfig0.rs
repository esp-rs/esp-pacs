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
#[doc = "System reset signal length selection. 0: 100 ns. 1: 200 ns. 2: 300 ns. 3: 400 ns. 4: 500 ns. 5: 800 ns. 6: 1.6 us. 7: 3.2 us.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WDT_RESET_LENGTH {
    #[doc = "0: 8 APB_CLK cycles (100 ns at 80 MHz)."]
    Cycles8   = 0,
    #[doc = "1: 16 APB_CLK cycles (200 ns at 80 MHz)."]
    Cycles16  = 1,
    #[doc = "2: 24 APB_CLK cycles (300 ns at 80 MHz)."]
    Cycles24  = 2,
    #[doc = "3: 32 APB_CLK cycles (400 ns at 80 MHz)."]
    Cycles32  = 3,
    #[doc = "4: 40 APB_CLK cycles (500 ns at 80 MHz)."]
    Cycles40  = 4,
    #[doc = "5: 64 APB_CLK cycles (800 ns at 80 MHz)."]
    Cycles64  = 5,
    #[doc = "6: 128 APB_CLK cycles (1.6 us at 80 MHz)."]
    Cycles128 = 6,
    #[doc = "7: 256 APB_CLK cycles (3.2 us at 80 MHz)."]
    Cycles256 = 7,
}
impl From<WDT_RESET_LENGTH> for u8 {
    #[inline(always)]
    fn from(variant: WDT_RESET_LENGTH) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for WDT_RESET_LENGTH {
    type Ux = u8;
}
impl crate::IsEnum for WDT_RESET_LENGTH {}
impl crate::FieldReader<WDT_RESET_LENGTH> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> WDT_RESET_LENGTH {
        match self.bits {
            0 => WDT_RESET_LENGTH::Cycles8,
            1 => WDT_RESET_LENGTH::Cycles16,
            2 => WDT_RESET_LENGTH::Cycles24,
            3 => WDT_RESET_LENGTH::Cycles32,
            4 => WDT_RESET_LENGTH::Cycles40,
            5 => WDT_RESET_LENGTH::Cycles64,
            6 => WDT_RESET_LENGTH::Cycles128,
            7 => WDT_RESET_LENGTH::Cycles256,
            _ => unreachable!(),
        }
    }
    #[doc = "8 APB_CLK cycles (100 ns at 80 MHz)."]
    #[inline(always)]
    pub fn is_cycles8(&self) -> bool {
        *self == WDT_RESET_LENGTH::Cycles8
    }
    #[doc = "16 APB_CLK cycles (200 ns at 80 MHz)."]
    #[inline(always)]
    pub fn is_cycles16(&self) -> bool {
        *self == WDT_RESET_LENGTH::Cycles16
    }
    #[doc = "24 APB_CLK cycles (300 ns at 80 MHz)."]
    #[inline(always)]
    pub fn is_cycles24(&self) -> bool {
        *self == WDT_RESET_LENGTH::Cycles24
    }
    #[doc = "32 APB_CLK cycles (400 ns at 80 MHz)."]
    #[inline(always)]
    pub fn is_cycles32(&self) -> bool {
        *self == WDT_RESET_LENGTH::Cycles32
    }
    #[doc = "40 APB_CLK cycles (500 ns at 80 MHz)."]
    #[inline(always)]
    pub fn is_cycles40(&self) -> bool {
        *self == WDT_RESET_LENGTH::Cycles40
    }
    #[doc = "64 APB_CLK cycles (800 ns at 80 MHz)."]
    #[inline(always)]
    pub fn is_cycles64(&self) -> bool {
        *self == WDT_RESET_LENGTH::Cycles64
    }
    #[doc = "128 APB_CLK cycles (1.6 us at 80 MHz)."]
    #[inline(always)]
    pub fn is_cycles128(&self) -> bool {
        *self == WDT_RESET_LENGTH::Cycles128
    }
    #[doc = "256 APB_CLK cycles (3.2 us at 80 MHz)."]
    #[inline(always)]
    pub fn is_cycles256(&self) -> bool {
        *self == WDT_RESET_LENGTH::Cycles256
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, WDT_RESET_LENGTH, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "8 APB_CLK cycles (100 ns at 80 MHz)."]
    #[inline(always)]
    pub fn cycles8(self) -> &'a mut REG::W {
        self.variant(WDT_RESET_LENGTH::Cycles8)
    }
    #[doc = "16 APB_CLK cycles (200 ns at 80 MHz)."]
    #[inline(always)]
    pub fn cycles16(self) -> &'a mut REG::W {
        self.variant(WDT_RESET_LENGTH::Cycles16)
    }
    #[doc = "24 APB_CLK cycles (300 ns at 80 MHz)."]
    #[inline(always)]
    pub fn cycles24(self) -> &'a mut REG::W {
        self.variant(WDT_RESET_LENGTH::Cycles24)
    }
    #[doc = "32 APB_CLK cycles (400 ns at 80 MHz)."]
    #[inline(always)]
    pub fn cycles32(self) -> &'a mut REG::W {
        self.variant(WDT_RESET_LENGTH::Cycles32)
    }
    #[doc = "40 APB_CLK cycles (500 ns at 80 MHz)."]
    #[inline(always)]
    pub fn cycles40(self) -> &'a mut REG::W {
        self.variant(WDT_RESET_LENGTH::Cycles40)
    }
    #[doc = "64 APB_CLK cycles (800 ns at 80 MHz)."]
    #[inline(always)]
    pub fn cycles64(self) -> &'a mut REG::W {
        self.variant(WDT_RESET_LENGTH::Cycles64)
    }
    #[doc = "128 APB_CLK cycles (1.6 us at 80 MHz)."]
    #[inline(always)]
    pub fn cycles128(self) -> &'a mut REG::W {
        self.variant(WDT_RESET_LENGTH::Cycles128)
    }
    #[doc = "256 APB_CLK cycles (3.2 us at 80 MHz)."]
    #[inline(always)]
    pub fn cycles256(self) -> &'a mut REG::W {
        self.variant(WDT_RESET_LENGTH::Cycles256)
    }
}
#[doc = "Stage 3 configuration. 0: off. 1: interrupt. 2: reset CPU. 3: reset system.\n\nValue on reset: 0"]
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
    #[doc = "3: Reset system."]
    ResetSystem = 3,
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
    pub const fn variant(&self) -> WDT_STAGE_ACTION {
        match self.bits {
            0 => WDT_STAGE_ACTION::Off,
            1 => WDT_STAGE_ACTION::Interrupt,
            2 => WDT_STAGE_ACTION::ResetCpu,
            3 => WDT_STAGE_ACTION::ResetSystem,
            _ => unreachable!(),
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
    #[doc = "Reset system."]
    #[inline(always)]
    pub fn is_reset_system(&self) -> bool {
        *self == WDT_STAGE_ACTION::ResetSystem
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, WDT_STAGE_ACTION, crate::Safe>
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
    #[doc = "Reset system."]
    #[inline(always)]
    pub fn reset_system(self) -> &'a mut REG::W {
        self.variant(WDT_STAGE_ACTION::ResetSystem)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 12 - Reserved."]
    #[inline(always)]
    pub fn wdt_appcpu_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - WDT reset CPU enable."]
    #[inline(always)]
    pub fn wdt_procpu_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - When set, Flash boot protection is enabled."]
    #[inline(always)]
    pub fn wdt_flashboot_mod_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 15:17 - System reset signal length selection. 0: 100 ns. 1: 200 ns. 2: 300 ns. 3: 400 ns. 4: 500 ns. 5: 800 ns. 6: 1.6 us. 7: 3.2 us."]
    #[inline(always)]
    pub fn wdt_sys_reset_length(&self) -> crate::FieldReader<WDT_RESET_LENGTH> {
        <crate::FieldReader<WDT_RESET_LENGTH>>::new(((self.bits >> 15) & 7) as u8)
    }
    #[doc = "Bits 18:20 - CPU reset signal length selection. 0: 100 ns. 1: 200 ns. 2: 300 ns. 3: 400 ns. 4: 500 ns. 5: 800 ns. 6: 1.6 us. 7: 3.2 us."]
    #[inline(always)]
    pub fn wdt_cpu_reset_length(&self) -> crate::FieldReader<WDT_RESET_LENGTH> {
        <crate::FieldReader<WDT_RESET_LENGTH>>::new(((self.bits >> 18) & 7) as u8)
    }
    #[doc = "Bit 21 - When set, a level type interrupt will occur at the timeout of a stage configured to generate an interrupt."]
    #[inline(always)]
    pub fn wdt_level_int_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - When set, an edge type interrupt will occur at the timeout of a stage configured to generate an interrupt."]
    #[inline(always)]
    pub fn wdt_edge_int_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 23:24 - Stage 3 configuration. 0: off. 1: interrupt. 2: reset CPU. 3: reset system."]
    #[inline(always)]
    pub fn wdt_stg3(&self) -> crate::FieldReader<WDT_STAGE_ACTION> {
        <crate::FieldReader<WDT_STAGE_ACTION>>::new(((self.bits >> 23) & 3) as u8)
    }
    #[doc = "Bits 25:26 - Stage 2 configuration. 0: off. 1: interrupt. 2: reset CPU. 3: reset system."]
    #[inline(always)]
    pub fn wdt_stg2(&self) -> crate::FieldReader<WDT_STAGE_ACTION> {
        <crate::FieldReader<WDT_STAGE_ACTION>>::new(((self.bits >> 25) & 3) as u8)
    }
    #[doc = "Bits 27:28 - Stage 1 configuration. 0: off. 1: interrupt. 2: reset CPU. 3: reset system."]
    #[inline(always)]
    pub fn wdt_stg1(&self) -> crate::FieldReader<WDT_STAGE_ACTION> {
        <crate::FieldReader<WDT_STAGE_ACTION>>::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bits 29:30 - Stage 0 configuration. 0: off. 1: interrupt. 2: reset CPU. 3: reset system."]
    #[inline(always)]
    pub fn wdt_stg0(&self) -> crate::FieldReader<WDT_STAGE_ACTION> {
        <crate::FieldReader<WDT_STAGE_ACTION>>::new(((self.bits >> 29) & 3) as u8)
    }
    #[doc = "Bit 31 - When set, MWDT is enabled."]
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
    #[doc = "Bit 12 - Reserved."]
    #[inline(always)]
    pub fn wdt_appcpu_reset_en(&mut self) -> crate::BitWriter<'_, WDTCONFIG0_SPEC> {
        <crate::BitWriter<'_, WDTCONFIG0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - WDT reset CPU enable."]
    #[inline(always)]
    pub fn wdt_procpu_reset_en(&mut self) -> crate::BitWriter<'_, WDTCONFIG0_SPEC> {
        <crate::BitWriter<'_, WDTCONFIG0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - When set, Flash boot protection is enabled."]
    #[inline(always)]
    pub fn wdt_flashboot_mod_en(&mut self) -> crate::BitWriter<'_, WDTCONFIG0_SPEC> {
        <crate::BitWriter<'_, WDTCONFIG0_SPEC>>::new(self, 14)
    }
    #[doc = "Bits 15:17 - System reset signal length selection. 0: 100 ns. 1: 200 ns. 2: 300 ns. 3: 400 ns. 4: 500 ns. 5: 800 ns. 6: 1.6 us. 7: 3.2 us."]
    #[inline(always)]
    pub fn wdt_sys_reset_length(
        &mut self,
    ) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3, WDT_RESET_LENGTH, crate::Safe> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3, WDT_RESET_LENGTH, crate::Safe>>::new(self, 15)
    }
    #[doc = "Bits 18:20 - CPU reset signal length selection. 0: 100 ns. 1: 200 ns. 2: 300 ns. 3: 400 ns. 4: 500 ns. 5: 800 ns. 6: 1.6 us. 7: 3.2 us."]
    #[inline(always)]
    pub fn wdt_cpu_reset_length(
        &mut self,
    ) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3, WDT_RESET_LENGTH, crate::Safe> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3, WDT_RESET_LENGTH, crate::Safe>>::new(self, 18)
    }
    #[doc = "Bit 21 - When set, a level type interrupt will occur at the timeout of a stage configured to generate an interrupt."]
    #[inline(always)]
    pub fn wdt_level_int_en(&mut self) -> crate::BitWriter<'_, WDTCONFIG0_SPEC> {
        <crate::BitWriter<'_, WDTCONFIG0_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - When set, an edge type interrupt will occur at the timeout of a stage configured to generate an interrupt."]
    #[inline(always)]
    pub fn wdt_edge_int_en(&mut self) -> crate::BitWriter<'_, WDTCONFIG0_SPEC> {
        <crate::BitWriter<'_, WDTCONFIG0_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:24 - Stage 3 configuration. 0: off. 1: interrupt. 2: reset CPU. 3: reset system."]
    #[inline(always)]
    pub fn wdt_stg3(
        &mut self,
    ) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 2, WDT_STAGE_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 2, WDT_STAGE_ACTION, crate::Safe>>::new(self, 23)
    }
    #[doc = "Bits 25:26 - Stage 2 configuration. 0: off. 1: interrupt. 2: reset CPU. 3: reset system."]
    #[inline(always)]
    pub fn wdt_stg2(
        &mut self,
    ) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 2, WDT_STAGE_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 2, WDT_STAGE_ACTION, crate::Safe>>::new(self, 25)
    }
    #[doc = "Bits 27:28 - Stage 1 configuration. 0: off. 1: interrupt. 2: reset CPU. 3: reset system."]
    #[inline(always)]
    pub fn wdt_stg1(
        &mut self,
    ) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 2, WDT_STAGE_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 2, WDT_STAGE_ACTION, crate::Safe>>::new(self, 27)
    }
    #[doc = "Bits 29:30 - Stage 0 configuration. 0: off. 1: interrupt. 2: reset CPU. 3: reset system."]
    #[inline(always)]
    pub fn wdt_stg0(
        &mut self,
    ) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 2, WDT_STAGE_ACTION, crate::Safe> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 2, WDT_STAGE_ACTION, crate::Safe>>::new(self, 29)
    }
    #[doc = "Bit 31 - When set, MWDT is enabled."]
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
    const RESET_VALUE: u32 = 0x0004_c000;
}
