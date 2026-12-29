#[doc = "Register `GPIO0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GPIO0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Select the drive strength of the pad during sleep mode. A higher value corresponds with a higher strength.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DRIVE_STRENGTH {
    #[doc = "0: Weakest drive strength (~5 mA)."]
    Ma5  = 0,
    #[doc = "1: Low drive strength (~10 mA)."]
    Ma10 = 1,
    #[doc = "2: Default drive strength (~20 mA)."]
    Ma20 = 2,
    #[doc = "3: Strongest drive strength (~40 mA)."]
    Ma40 = 3,
}
impl From<DRIVE_STRENGTH> for u8 {
    #[inline(always)]
    fn from(variant: DRIVE_STRENGTH) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for DRIVE_STRENGTH {
    type Ux = u8;
}
impl crate::IsEnum for DRIVE_STRENGTH {}
impl crate::FieldReader<DRIVE_STRENGTH> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DRIVE_STRENGTH {
        match self.bits {
            0 => DRIVE_STRENGTH::Ma5,
            1 => DRIVE_STRENGTH::Ma10,
            2 => DRIVE_STRENGTH::Ma20,
            3 => DRIVE_STRENGTH::Ma40,
            _ => unreachable!(),
        }
    }
    #[doc = "Weakest drive strength (~5 mA)."]
    #[inline(always)]
    pub fn is_ma5(&self) -> bool {
        *self == DRIVE_STRENGTH::Ma5
    }
    #[doc = "Low drive strength (~10 mA)."]
    #[inline(always)]
    pub fn is_ma10(&self) -> bool {
        *self == DRIVE_STRENGTH::Ma10
    }
    #[doc = "Default drive strength (~20 mA)."]
    #[inline(always)]
    pub fn is_ma20(&self) -> bool {
        *self == DRIVE_STRENGTH::Ma20
    }
    #[doc = "Strongest drive strength (~40 mA)."]
    #[inline(always)]
    pub fn is_ma40(&self) -> bool {
        *self == DRIVE_STRENGTH::Ma40
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, DRIVE_STRENGTH, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Weakest drive strength (~5 mA)."]
    #[inline(always)]
    pub fn ma5(self) -> &'a mut REG::W {
        self.variant(DRIVE_STRENGTH::Ma5)
    }
    #[doc = "Low drive strength (~10 mA)."]
    #[inline(always)]
    pub fn ma10(self) -> &'a mut REG::W {
        self.variant(DRIVE_STRENGTH::Ma10)
    }
    #[doc = "Default drive strength (~20 mA)."]
    #[inline(always)]
    pub fn ma20(self) -> &'a mut REG::W {
        self.variant(DRIVE_STRENGTH::Ma20)
    }
    #[doc = "Strongest drive strength (~40 mA)."]
    #[inline(always)]
    pub fn ma40(self) -> &'a mut REG::W {
        self.variant(DRIVE_STRENGTH::Ma40)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Output enable of the pad in sleep mode. 1: enable output; 0: disable output."]
    #[inline(always)]
    pub fn mcu_oe(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Sleep mode selection of this pad. Set to 1 to put the pad in sleep mode."]
    #[inline(always)]
    pub fn slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Pull-down enable of the pad during sleep mode. 1: internal pull-down enabled; 0: internal pull-down disabled."]
    #[inline(always)]
    pub fn mcu_wpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Pull-up enable of the pad during sleep mode. 1: internal pull-up enabled; 0: internal pull-up disabled."]
    #[inline(always)]
    pub fn mcu_wpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Input enable of the pad during sleep mode. 1: input enabled; 0: input disabled."]
    #[inline(always)]
    pub fn mcu_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:6 - Select the drive strength of the pad during sleep mode. A higher value corresponds with a higher strength."]
    #[inline(always)]
    pub fn mcu_drv(&self) -> crate::FieldReader<DRIVE_STRENGTH> {
        <crate::FieldReader<DRIVE_STRENGTH>>::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bit 7 - Pull-down enable of the pad. 1: internal pull-down enabled, 0: internal pull-down disabled. GPIO pins 34-39 are input-only. These pins do not feature an output driver or internal pull- up/pull-down circuitry, therefore, their FUN_WPD is always 0."]
    #[inline(always)]
    pub fn fun_wpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Pull-up enable of the pad. 1: internal pull-up enabled; 0: internal pull-up disabled. GPIO pins 34-39 are input-only. These pins do not feature an output driver or internal pull- up/pull- down circuitry, therefore, their FUN_WPU is always 0."]
    #[inline(always)]
    pub fn fun_wpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Input enable of the pad. 1: input enabled; 0: input disabled."]
    #[inline(always)]
    pub fn fun_ie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:11 - Select the drive strength of the pad. A higher value corresponds with a higher strength. For GPIO34-39, FUN_DRV is always 0. For detailed drive strength, please see note 8 in Table ”Notes on ESP32 Pin Lists”, in ESP32 Datasheet."]
    #[inline(always)]
    pub fn fun_drv(&self) -> crate::FieldReader<DRIVE_STRENGTH> {
        <crate::FieldReader<DRIVE_STRENGTH>>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:14 - Select the IO_MUX function for this signal. 0 selects Function 0, 1 selects Function 1, etc."]
    #[inline(always)]
    pub fn mcu_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Output enable of the pad in sleep mode. 1: enable output; 0: disable output."]
    #[inline(always)]
    pub fn mcu_oe(&mut self) -> crate::BitWriter<'_, GPIO0_SPEC> {
        <crate::BitWriter<'_, GPIO0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Sleep mode selection of this pad. Set to 1 to put the pad in sleep mode."]
    #[inline(always)]
    pub fn slp_sel(&mut self) -> crate::BitWriter<'_, GPIO0_SPEC> {
        <crate::BitWriter<'_, GPIO0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Pull-down enable of the pad during sleep mode. 1: internal pull-down enabled; 0: internal pull-down disabled."]
    #[inline(always)]
    pub fn mcu_wpd(&mut self) -> crate::BitWriter<'_, GPIO0_SPEC> {
        <crate::BitWriter<'_, GPIO0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Pull-up enable of the pad during sleep mode. 1: internal pull-up enabled; 0: internal pull-up disabled."]
    #[inline(always)]
    pub fn mcu_wpu(&mut self) -> crate::BitWriter<'_, GPIO0_SPEC> {
        <crate::BitWriter<'_, GPIO0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Input enable of the pad during sleep mode. 1: input enabled; 0: input disabled."]
    #[inline(always)]
    pub fn mcu_ie(&mut self) -> crate::BitWriter<'_, GPIO0_SPEC> {
        <crate::BitWriter<'_, GPIO0_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:6 - Select the drive strength of the pad during sleep mode. A higher value corresponds with a higher strength."]
    #[inline(always)]
    pub fn mcu_drv(
        &mut self,
    ) -> crate::FieldWriter<'_, GPIO0_SPEC, 2, DRIVE_STRENGTH, crate::Safe> {
        <crate::FieldWriter<'_, GPIO0_SPEC, 2, DRIVE_STRENGTH, crate::Safe>>::new(self, 5)
    }
    #[doc = "Bit 7 - Pull-down enable of the pad. 1: internal pull-down enabled, 0: internal pull-down disabled. GPIO pins 34-39 are input-only. These pins do not feature an output driver or internal pull- up/pull-down circuitry, therefore, their FUN_WPD is always 0."]
    #[inline(always)]
    pub fn fun_wpd(&mut self) -> crate::BitWriter<'_, GPIO0_SPEC> {
        <crate::BitWriter<'_, GPIO0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Pull-up enable of the pad. 1: internal pull-up enabled; 0: internal pull-up disabled. GPIO pins 34-39 are input-only. These pins do not feature an output driver or internal pull- up/pull- down circuitry, therefore, their FUN_WPU is always 0."]
    #[inline(always)]
    pub fn fun_wpu(&mut self) -> crate::BitWriter<'_, GPIO0_SPEC> {
        <crate::BitWriter<'_, GPIO0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Input enable of the pad. 1: input enabled; 0: input disabled."]
    #[inline(always)]
    pub fn fun_ie(&mut self) -> crate::BitWriter<'_, GPIO0_SPEC> {
        <crate::BitWriter<'_, GPIO0_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 10:11 - Select the drive strength of the pad. A higher value corresponds with a higher strength. For GPIO34-39, FUN_DRV is always 0. For detailed drive strength, please see note 8 in Table ”Notes on ESP32 Pin Lists”, in ESP32 Datasheet."]
    #[inline(always)]
    pub fn fun_drv(
        &mut self,
    ) -> crate::FieldWriter<'_, GPIO0_SPEC, 2, DRIVE_STRENGTH, crate::Safe> {
        <crate::FieldWriter<'_, GPIO0_SPEC, 2, DRIVE_STRENGTH, crate::Safe>>::new(self, 10)
    }
    #[doc = "Bits 12:14 - Select the IO_MUX function for this signal. 0 selects Function 0, 1 selects Function 1, etc."]
    #[inline(always)]
    pub fn mcu_sel(&mut self) -> crate::FieldWriter<'_, GPIO0_SPEC, 3> {
        <crate::FieldWriter<'_, GPIO0_SPEC, 3>>::new(self, 12)
    }
}
#[doc = "`GPIO0` register"]
pub struct GPIO0_SPEC;
unsafe impl crate::RegisterSpec for GPIO0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
