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
#[doc = "length of system reset selection. 0: 100ns 1: 200ns 2: 300ns 3: 400ns 4: 500ns 5: 800ns 6: 1.6us 7: 3.2us\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WDT_SYS_RESET_LENGTH {
    #[doc = "0: 100ns"]
    Ns100  = 0,
    #[doc = "1: 200ns"]
    Ns200  = 1,
    #[doc = "2: 300ns"]
    Ns300  = 2,
    #[doc = "3: 400ns"]
    Ns400  = 3,
    #[doc = "4: 500ns"]
    Ns500  = 4,
    #[doc = "5: 800ns"]
    Ns800  = 5,
    #[doc = "6: 1.6us"]
    Ns1600 = 6,
    #[doc = "7: 3.2us"]
    Ns3200 = 7,
}
impl From<WDT_SYS_RESET_LENGTH> for u8 {
    #[inline(always)]
    fn from(variant: WDT_SYS_RESET_LENGTH) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for WDT_SYS_RESET_LENGTH {
    type Ux = u8;
}
impl crate::IsEnum for WDT_SYS_RESET_LENGTH {}
impl crate::FieldReader<WDT_SYS_RESET_LENGTH> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> WDT_SYS_RESET_LENGTH {
        match self.bits {
            0 => WDT_SYS_RESET_LENGTH::Ns100,
            1 => WDT_SYS_RESET_LENGTH::Ns200,
            2 => WDT_SYS_RESET_LENGTH::Ns300,
            3 => WDT_SYS_RESET_LENGTH::Ns400,
            4 => WDT_SYS_RESET_LENGTH::Ns500,
            5 => WDT_SYS_RESET_LENGTH::Ns800,
            6 => WDT_SYS_RESET_LENGTH::Ns1600,
            7 => WDT_SYS_RESET_LENGTH::Ns3200,
            _ => unreachable!(),
        }
    }
    #[doc = "100ns"]
    #[inline(always)]
    pub fn is_ns100(&self) -> bool {
        *self == WDT_SYS_RESET_LENGTH::Ns100
    }
    #[doc = "200ns"]
    #[inline(always)]
    pub fn is_ns200(&self) -> bool {
        *self == WDT_SYS_RESET_LENGTH::Ns200
    }
    #[doc = "300ns"]
    #[inline(always)]
    pub fn is_ns300(&self) -> bool {
        *self == WDT_SYS_RESET_LENGTH::Ns300
    }
    #[doc = "400ns"]
    #[inline(always)]
    pub fn is_ns400(&self) -> bool {
        *self == WDT_SYS_RESET_LENGTH::Ns400
    }
    #[doc = "500ns"]
    #[inline(always)]
    pub fn is_ns500(&self) -> bool {
        *self == WDT_SYS_RESET_LENGTH::Ns500
    }
    #[doc = "800ns"]
    #[inline(always)]
    pub fn is_ns800(&self) -> bool {
        *self == WDT_SYS_RESET_LENGTH::Ns800
    }
    #[doc = "1.6us"]
    #[inline(always)]
    pub fn is_ns1600(&self) -> bool {
        *self == WDT_SYS_RESET_LENGTH::Ns1600
    }
    #[doc = "3.2us"]
    #[inline(always)]
    pub fn is_ns3200(&self) -> bool {
        *self == WDT_SYS_RESET_LENGTH::Ns3200
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, WDT_SYS_RESET_LENGTH, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "100ns"]
    #[inline(always)]
    pub fn ns100(self) -> &'a mut REG::W {
        self.variant(WDT_SYS_RESET_LENGTH::Ns100)
    }
    #[doc = "200ns"]
    #[inline(always)]
    pub fn ns200(self) -> &'a mut REG::W {
        self.variant(WDT_SYS_RESET_LENGTH::Ns200)
    }
    #[doc = "300ns"]
    #[inline(always)]
    pub fn ns300(self) -> &'a mut REG::W {
        self.variant(WDT_SYS_RESET_LENGTH::Ns300)
    }
    #[doc = "400ns"]
    #[inline(always)]
    pub fn ns400(self) -> &'a mut REG::W {
        self.variant(WDT_SYS_RESET_LENGTH::Ns400)
    }
    #[doc = "500ns"]
    #[inline(always)]
    pub fn ns500(self) -> &'a mut REG::W {
        self.variant(WDT_SYS_RESET_LENGTH::Ns500)
    }
    #[doc = "800ns"]
    #[inline(always)]
    pub fn ns800(self) -> &'a mut REG::W {
        self.variant(WDT_SYS_RESET_LENGTH::Ns800)
    }
    #[doc = "1.6us"]
    #[inline(always)]
    pub fn ns1600(self) -> &'a mut REG::W {
        self.variant(WDT_SYS_RESET_LENGTH::Ns1600)
    }
    #[doc = "3.2us"]
    #[inline(always)]
    pub fn ns3200(self) -> &'a mut REG::W {
        self.variant(WDT_SYS_RESET_LENGTH::Ns3200)
    }
}
#[doc = "length of CPU reset selection. 0: 100ns 1: 200ns 2: 300ns 3: 400ns 4: 500ns 5: 800ns 6: 1.6us 7: 3.2us\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WDT_CPU_RESET_LENGTH {
    #[doc = "0: 100ns"]
    Ns100  = 0,
    #[doc = "1: 200ns"]
    Ns200  = 1,
    #[doc = "2: 300ns"]
    Ns300  = 2,
    #[doc = "3: 400ns"]
    Ns400  = 3,
    #[doc = "4: 500ns"]
    Ns500  = 4,
    #[doc = "5: 800ns"]
    Ns800  = 5,
    #[doc = "6: 1.6us"]
    Ns1600 = 6,
    #[doc = "7: 3.2us"]
    Ns3200 = 7,
}
impl From<WDT_CPU_RESET_LENGTH> for u8 {
    #[inline(always)]
    fn from(variant: WDT_CPU_RESET_LENGTH) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for WDT_CPU_RESET_LENGTH {
    type Ux = u8;
}
impl crate::IsEnum for WDT_CPU_RESET_LENGTH {}
impl crate::FieldReader<WDT_CPU_RESET_LENGTH> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> WDT_CPU_RESET_LENGTH {
        match self.bits {
            0 => WDT_CPU_RESET_LENGTH::Ns100,
            1 => WDT_CPU_RESET_LENGTH::Ns200,
            2 => WDT_CPU_RESET_LENGTH::Ns300,
            3 => WDT_CPU_RESET_LENGTH::Ns400,
            4 => WDT_CPU_RESET_LENGTH::Ns500,
            5 => WDT_CPU_RESET_LENGTH::Ns800,
            6 => WDT_CPU_RESET_LENGTH::Ns1600,
            7 => WDT_CPU_RESET_LENGTH::Ns3200,
            _ => unreachable!(),
        }
    }
    #[doc = "100ns"]
    #[inline(always)]
    pub fn is_ns100(&self) -> bool {
        *self == WDT_CPU_RESET_LENGTH::Ns100
    }
    #[doc = "200ns"]
    #[inline(always)]
    pub fn is_ns200(&self) -> bool {
        *self == WDT_CPU_RESET_LENGTH::Ns200
    }
    #[doc = "300ns"]
    #[inline(always)]
    pub fn is_ns300(&self) -> bool {
        *self == WDT_CPU_RESET_LENGTH::Ns300
    }
    #[doc = "400ns"]
    #[inline(always)]
    pub fn is_ns400(&self) -> bool {
        *self == WDT_CPU_RESET_LENGTH::Ns400
    }
    #[doc = "500ns"]
    #[inline(always)]
    pub fn is_ns500(&self) -> bool {
        *self == WDT_CPU_RESET_LENGTH::Ns500
    }
    #[doc = "800ns"]
    #[inline(always)]
    pub fn is_ns800(&self) -> bool {
        *self == WDT_CPU_RESET_LENGTH::Ns800
    }
    #[doc = "1.6us"]
    #[inline(always)]
    pub fn is_ns1600(&self) -> bool {
        *self == WDT_CPU_RESET_LENGTH::Ns1600
    }
    #[doc = "3.2us"]
    #[inline(always)]
    pub fn is_ns3200(&self) -> bool {
        *self == WDT_CPU_RESET_LENGTH::Ns3200
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, WDT_CPU_RESET_LENGTH, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "100ns"]
    #[inline(always)]
    pub fn ns100(self) -> &'a mut REG::W {
        self.variant(WDT_CPU_RESET_LENGTH::Ns100)
    }
    #[doc = "200ns"]
    #[inline(always)]
    pub fn ns200(self) -> &'a mut REG::W {
        self.variant(WDT_CPU_RESET_LENGTH::Ns200)
    }
    #[doc = "300ns"]
    #[inline(always)]
    pub fn ns300(self) -> &'a mut REG::W {
        self.variant(WDT_CPU_RESET_LENGTH::Ns300)
    }
    #[doc = "400ns"]
    #[inline(always)]
    pub fn ns400(self) -> &'a mut REG::W {
        self.variant(WDT_CPU_RESET_LENGTH::Ns400)
    }
    #[doc = "500ns"]
    #[inline(always)]
    pub fn ns500(self) -> &'a mut REG::W {
        self.variant(WDT_CPU_RESET_LENGTH::Ns500)
    }
    #[doc = "800ns"]
    #[inline(always)]
    pub fn ns800(self) -> &'a mut REG::W {
        self.variant(WDT_CPU_RESET_LENGTH::Ns800)
    }
    #[doc = "1.6us"]
    #[inline(always)]
    pub fn ns1600(self) -> &'a mut REG::W {
        self.variant(WDT_CPU_RESET_LENGTH::Ns1600)
    }
    #[doc = "3.2us"]
    #[inline(always)]
    pub fn ns3200(self) -> &'a mut REG::W {
        self.variant(WDT_CPU_RESET_LENGTH::Ns3200)
    }
}
#[doc = "Stage 3 configuration. 0: off 1: interrupt 2: reset CPU 3: reset system\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WDT_STG3 {
    #[doc = "0: Off"]
    Off       = 0,
    #[doc = "1: Interrupt"]
    Interrupt = 1,
    #[doc = "2: Reset CPU"]
    Reset     = 2,
    #[doc = "3: Reset system"]
    ResetSys  = 3,
}
impl From<WDT_STG3> for u8 {
    #[inline(always)]
    fn from(variant: WDT_STG3) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for WDT_STG3 {
    type Ux = u8;
}
impl crate::IsEnum for WDT_STG3 {}
impl crate::FieldReader<WDT_STG3> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> WDT_STG3 {
        match self.bits {
            0 => WDT_STG3::Off,
            1 => WDT_STG3::Interrupt,
            2 => WDT_STG3::Reset,
            3 => WDT_STG3::ResetSys,
            _ => unreachable!(),
        }
    }
    #[doc = "Off"]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == WDT_STG3::Off
    }
    #[doc = "Interrupt"]
    #[inline(always)]
    pub fn is_interrupt(&self) -> bool {
        *self == WDT_STG3::Interrupt
    }
    #[doc = "Reset CPU"]
    #[inline(always)]
    pub fn is_reset(&self) -> bool {
        *self == WDT_STG3::Reset
    }
    #[doc = "Reset system"]
    #[inline(always)]
    pub fn is_reset_sys(&self) -> bool {
        *self == WDT_STG3::ResetSys
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, WDT_STG3, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Off"]
    #[inline(always)]
    pub fn off(self) -> &'a mut REG::W {
        self.variant(WDT_STG3::Off)
    }
    #[doc = "Interrupt"]
    #[inline(always)]
    pub fn interrupt(self) -> &'a mut REG::W {
        self.variant(WDT_STG3::Interrupt)
    }
    #[doc = "Reset CPU"]
    #[inline(always)]
    pub fn reset(self) -> &'a mut REG::W {
        self.variant(WDT_STG3::Reset)
    }
    #[doc = "Reset system"]
    #[inline(always)]
    pub fn reset_sys(self) -> &'a mut REG::W {
        self.variant(WDT_STG3::ResetSys)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 14 - When set flash boot protection is enabled"]
    #[inline(always)]
    pub fn wdt_flashboot_mod_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 15:17 - length of system reset selection. 0: 100ns 1: 200ns 2: 300ns 3: 400ns 4: 500ns 5: 800ns 6: 1.6us 7: 3.2us"]
    #[inline(always)]
    pub fn wdt_sys_reset_length(&self) -> crate::FieldReader<WDT_SYS_RESET_LENGTH> {
        <crate::FieldReader<WDT_SYS_RESET_LENGTH>>::new(((self.bits >> 15) & 7) as u8)
    }
    #[doc = "Bits 18:20 - length of CPU reset selection. 0: 100ns 1: 200ns 2: 300ns 3: 400ns 4: 500ns 5: 800ns 6: 1.6us 7: 3.2us"]
    #[inline(always)]
    pub fn wdt_cpu_reset_length(&self) -> crate::FieldReader<WDT_CPU_RESET_LENGTH> {
        <crate::FieldReader<WDT_CPU_RESET_LENGTH>>::new(((self.bits >> 18) & 7) as u8)
    }
    #[doc = "Bit 21 - When set level type interrupt generation is enabled"]
    #[inline(always)]
    pub fn wdt_level_int_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - When set edge type interrupt generation is enabled"]
    #[inline(always)]
    pub fn wdt_edge_int_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 23:24 - Stage 3 configuration. 0: off 1: interrupt 2: reset CPU 3: reset system"]
    #[inline(always)]
    pub fn wdt_stg3(&self) -> crate::FieldReader<WDT_STG3> {
        <crate::FieldReader<WDT_STG3>>::new(((self.bits >> 23) & 3) as u8)
    }
    #[doc = "Bits 25:26 - Stage 2 configuration. 0: off 1: interrupt 2: reset CPU 3: reset system"]
    #[inline(always)]
    pub fn wdt_stg2(&self) -> crate::FieldReader<WDT_STG3> {
        <crate::FieldReader<WDT_STG3>>::new(((self.bits >> 25) & 3) as u8)
    }
    #[doc = "Bits 27:28 - Stage 1 configuration. 0: off 1: interrupt 2: reset CPU 3: reset system"]
    #[inline(always)]
    pub fn wdt_stg1(&self) -> crate::FieldReader<WDT_STG3> {
        <crate::FieldReader<WDT_STG3>>::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bits 29:30 - Stage 0 configuration. 0: off 1: interrupt 2: reset CPU 3: reset system"]
    #[inline(always)]
    pub fn wdt_stg0(&self) -> crate::FieldReader<WDT_STG3> {
        <crate::FieldReader<WDT_STG3>>::new(((self.bits >> 29) & 3) as u8)
    }
    #[doc = "Bit 31 - When set SWDT is enabled"]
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
    #[doc = "Bit 14 - When set flash boot protection is enabled"]
    #[inline(always)]
    pub fn wdt_flashboot_mod_en(&mut self) -> crate::BitWriter<'_, WDTCONFIG0_SPEC> {
        <crate::BitWriter<'_, WDTCONFIG0_SPEC>>::new(self, 14)
    }
    #[doc = "Bits 15:17 - length of system reset selection. 0: 100ns 1: 200ns 2: 300ns 3: 400ns 4: 500ns 5: 800ns 6: 1.6us 7: 3.2us"]
    #[inline(always)]
    pub fn wdt_sys_reset_length(
        &mut self,
    ) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3, WDT_SYS_RESET_LENGTH, crate::Safe> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3, WDT_SYS_RESET_LENGTH, crate::Safe>>::new(
            self, 15,
        )
    }
    #[doc = "Bits 18:20 - length of CPU reset selection. 0: 100ns 1: 200ns 2: 300ns 3: 400ns 4: 500ns 5: 800ns 6: 1.6us 7: 3.2us"]
    #[inline(always)]
    pub fn wdt_cpu_reset_length(
        &mut self,
    ) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3, WDT_CPU_RESET_LENGTH, crate::Safe> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 3, WDT_CPU_RESET_LENGTH, crate::Safe>>::new(
            self, 18,
        )
    }
    #[doc = "Bit 21 - When set level type interrupt generation is enabled"]
    #[inline(always)]
    pub fn wdt_level_int_en(&mut self) -> crate::BitWriter<'_, WDTCONFIG0_SPEC> {
        <crate::BitWriter<'_, WDTCONFIG0_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - When set edge type interrupt generation is enabled"]
    #[inline(always)]
    pub fn wdt_edge_int_en(&mut self) -> crate::BitWriter<'_, WDTCONFIG0_SPEC> {
        <crate::BitWriter<'_, WDTCONFIG0_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:24 - Stage 3 configuration. 0: off 1: interrupt 2: reset CPU 3: reset system"]
    #[inline(always)]
    pub fn wdt_stg3(
        &mut self,
    ) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 2, WDT_STG3, crate::Safe> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 2, WDT_STG3, crate::Safe>>::new(self, 23)
    }
    #[doc = "Bits 25:26 - Stage 2 configuration. 0: off 1: interrupt 2: reset CPU 3: reset system"]
    #[inline(always)]
    pub fn wdt_stg2(
        &mut self,
    ) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 2, WDT_STG3, crate::Safe> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 2, WDT_STG3, crate::Safe>>::new(self, 25)
    }
    #[doc = "Bits 27:28 - Stage 1 configuration. 0: off 1: interrupt 2: reset CPU 3: reset system"]
    #[inline(always)]
    pub fn wdt_stg1(
        &mut self,
    ) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 2, WDT_STG3, crate::Safe> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 2, WDT_STG3, crate::Safe>>::new(self, 27)
    }
    #[doc = "Bits 29:30 - Stage 0 configuration. 0: off 1: interrupt 2: reset CPU 3: reset system"]
    #[inline(always)]
    pub fn wdt_stg0(
        &mut self,
    ) -> crate::FieldWriter<'_, WDTCONFIG0_SPEC, 2, WDT_STG3, crate::Safe> {
        <crate::FieldWriter<'_, WDTCONFIG0_SPEC, 2, WDT_STG3, crate::Safe>>::new(self, 29)
    }
    #[doc = "Bit 31 - When set SWDT is enabled"]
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
