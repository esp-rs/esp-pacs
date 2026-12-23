#[doc = "Register `CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "0: single mode, 1: double mode, 2: alternate mode\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WORK_MODE {
    #[doc = "0: Single SAR ADC mode (selected by SAR_SEL)."]
    Single    = 0,
    #[doc = "1: Double SAR ADC mode (SAR1 and SAR2 convert simultaneously)."]
    Double    = 1,
    #[doc = "2: Alternate SAR ADC mode (SAR1 and SAR2 convert alternately)."]
    Alternate = 2,
}
impl From<WORK_MODE> for u8 {
    #[inline(always)]
    fn from(variant: WORK_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for WORK_MODE {
    type Ux = u8;
}
impl crate::IsEnum for WORK_MODE {}
impl crate::FieldReader<WORK_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<WORK_MODE> {
        match self.bits {
            0 => Some(WORK_MODE::Single),
            1 => Some(WORK_MODE::Double),
            2 => Some(WORK_MODE::Alternate),
            _ => None,
        }
    }
    #[doc = "Single SAR ADC mode (selected by SAR_SEL)."]
    #[inline(always)]
    pub fn is_single(&self) -> bool {
        *self == WORK_MODE::Single
    }
    #[doc = "Double SAR ADC mode (SAR1 and SAR2 convert simultaneously)."]
    #[inline(always)]
    pub fn is_double(&self) -> bool {
        *self == WORK_MODE::Double
    }
    #[doc = "Alternate SAR ADC mode (SAR1 and SAR2 convert alternately)."]
    #[inline(always)]
    pub fn is_alternate(&self) -> bool {
        *self == WORK_MODE::Alternate
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, WORK_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Single SAR ADC mode (selected by SAR_SEL)."]
    #[inline(always)]
    pub fn single(self) -> &'a mut REG::W {
        self.variant(WORK_MODE::Single)
    }
    #[doc = "Double SAR ADC mode (SAR1 and SAR2 convert simultaneously)."]
    #[inline(always)]
    pub fn double(self) -> &'a mut REG::W {
        self.variant(WORK_MODE::Double)
    }
    #[doc = "Alternate SAR ADC mode (SAR1 and SAR2 convert alternately)."]
    #[inline(always)]
    pub fn alternate(self) -> &'a mut REG::W {
        self.variant(WORK_MODE::Alternate)
    }
}
#[doc = "0: SAR1, 1: SAR2, only work for single SAR mode\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SAR_SEL {
    #[doc = "0: Select SAR ADC 1 in single mode."]
    Sar1 = 0,
    #[doc = "1: Select SAR ADC 2 in single mode."]
    Sar2 = 1,
}
impl From<SAR_SEL> for bool {
    #[inline(always)]
    fn from(variant: SAR_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<SAR_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SAR_SEL {
        match self.bits {
            false => SAR_SEL::Sar1,
            true => SAR_SEL::Sar2,
        }
    }
    #[doc = "Select SAR ADC 1 in single mode."]
    #[inline(always)]
    pub fn is_sar1(&self) -> bool {
        *self == SAR_SEL::Sar1
    }
    #[doc = "Select SAR ADC 2 in single mode."]
    #[inline(always)]
    pub fn is_sar2(&self) -> bool {
        *self == SAR_SEL::Sar2
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, SAR_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Select SAR ADC 1 in single mode."]
    #[inline(always)]
    pub fn sar1(self) -> &'a mut REG::W {
        self.variant(SAR_SEL::Sar1)
    }
    #[doc = "Select SAR ADC 2 in single mode."]
    #[inline(always)]
    pub fn sar2(self) -> &'a mut REG::W {
        self.variant(SAR_SEL::Sar2)
    }
}
#[doc = "force option to xpd sar1 blocks\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum XPD_SAR1_FORCE {
    #[doc = "0: Use FSM to control power down"]
    Fsm = 0,
    #[doc = "2: Force power down"]
    Pd  = 2,
    #[doc = "3: Force power up"]
    Pu  = 3,
}
impl From<XPD_SAR1_FORCE> for u8 {
    #[inline(always)]
    fn from(variant: XPD_SAR1_FORCE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for XPD_SAR1_FORCE {
    type Ux = u8;
}
impl crate::IsEnum for XPD_SAR1_FORCE {}
impl crate::FieldReader<XPD_SAR1_FORCE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<XPD_SAR1_FORCE> {
        match self.bits {
            0 => Some(XPD_SAR1_FORCE::Fsm),
            2 => Some(XPD_SAR1_FORCE::Pd),
            3 => Some(XPD_SAR1_FORCE::Pu),
            _ => None,
        }
    }
    #[doc = "Use FSM to control power down"]
    #[inline(always)]
    pub fn is_fsm(&self) -> bool {
        *self == XPD_SAR1_FORCE::Fsm
    }
    #[doc = "Force power down"]
    #[inline(always)]
    pub fn is_pd(&self) -> bool {
        *self == XPD_SAR1_FORCE::Pd
    }
    #[doc = "Force power up"]
    #[inline(always)]
    pub fn is_pu(&self) -> bool {
        *self == XPD_SAR1_FORCE::Pu
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, XPD_SAR1_FORCE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Use FSM to control power down"]
    #[inline(always)]
    pub fn fsm(self) -> &'a mut REG::W {
        self.variant(XPD_SAR1_FORCE::Fsm)
    }
    #[doc = "Force power down"]
    #[inline(always)]
    pub fn pd(self) -> &'a mut REG::W {
        self.variant(XPD_SAR1_FORCE::Pd)
    }
    #[doc = "Force power up"]
    #[inline(always)]
    pub fn pu(self) -> &'a mut REG::W {
        self.variant(XPD_SAR1_FORCE::Pu)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn start_force(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - 0: single mode, 1: double mode, 2: alternate mode"]
    #[inline(always)]
    pub fn work_mode(&self) -> crate::FieldReader<WORK_MODE> {
        <crate::FieldReader<WORK_MODE>>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4 - 0: SAR1, 1: SAR2, only work for single SAR mode"]
    #[inline(always)]
    pub fn sar_sel(&self) -> crate::BitReader<SAR_SEL> {
        <crate::BitReader<SAR_SEL>>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn sar_clk_gated(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:13 - SAR clock divider"]
    #[inline(always)]
    pub fn sar_clk_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0xff) as u8)
    }
    #[doc = "Bits 14:17 - 0 ~ 15 means length 1 ~ 16"]
    #[inline(always)]
    pub fn sar1_patt_len(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x0f) as u8)
    }
    #[doc = "Bits 18:21 - 0 ~ 15 means length 1 ~ 16"]
    #[inline(always)]
    pub fn sar2_patt_len(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x0f) as u8)
    }
    #[doc = "Bit 22 - clear the pointer of pattern table for DIG ADC1 CTRL"]
    #[inline(always)]
    pub fn sar1_patt_p_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - clear the pointer of pattern table for DIG ADC2 CTRL"]
    #[inline(always)]
    pub fn sar2_patt_p_clear(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - 1: sar_sel will be coded by the MSB of the 16-bit output data, in this case the resolution should not be larger than 11 bits."]
    #[inline(always)]
    pub fn data_sar_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - 1: I2S input data is from SAR ADC (for DMA), 0: I2S input data is from GPIO matrix"]
    #[inline(always)]
    pub fn data_to_i2s(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bits 26:27 - force option to xpd sar1 blocks"]
    #[inline(always)]
    pub fn xpd_sar1_force(&self) -> crate::FieldReader<XPD_SAR1_FORCE> {
        <crate::FieldReader<XPD_SAR1_FORCE>>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - force option to xpd sar2 blocks"]
    #[inline(always)]
    pub fn xpd_sar2_force(&self) -> crate::FieldReader<XPD_SAR1_FORCE> {
        <crate::FieldReader<XPD_SAR1_FORCE>>::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - wait arbit signal stable after sar_done"]
    #[inline(always)]
    pub fn wait_arb_cycle(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn start_force(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn start(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:3 - 0: single mode, 1: double mode, 2: alternate mode"]
    #[inline(always)]
    pub fn work_mode(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 2, WORK_MODE> {
        <crate::FieldWriter<'_, CTRL_SPEC, 2, WORK_MODE>>::new(self, 2)
    }
    #[doc = "Bit 4 - 0: SAR1, 1: SAR2, only work for single SAR mode"]
    #[inline(always)]
    pub fn sar_sel(&mut self) -> crate::BitWriter<'_, CTRL_SPEC, SAR_SEL> {
        <crate::BitWriter<'_, CTRL_SPEC, SAR_SEL>>::new(self, 4)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn sar_clk_gated(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 6:13 - SAR clock divider"]
    #[inline(always)]
    pub fn sar_clk_div(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, CTRL_SPEC, 8>>::new(self, 6)
    }
    #[doc = "Bits 14:17 - 0 ~ 15 means length 1 ~ 16"]
    #[inline(always)]
    pub fn sar1_patt_len(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, CTRL_SPEC, 4>>::new(self, 14)
    }
    #[doc = "Bits 18:21 - 0 ~ 15 means length 1 ~ 16"]
    #[inline(always)]
    pub fn sar2_patt_len(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, CTRL_SPEC, 4>>::new(self, 18)
    }
    #[doc = "Bit 22 - clear the pointer of pattern table for DIG ADC1 CTRL"]
    #[inline(always)]
    pub fn sar1_patt_p_clear(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - clear the pointer of pattern table for DIG ADC2 CTRL"]
    #[inline(always)]
    pub fn sar2_patt_p_clear(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - 1: sar_sel will be coded by the MSB of the 16-bit output data, in this case the resolution should not be larger than 11 bits."]
    #[inline(always)]
    pub fn data_sar_sel(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - 1: I2S input data is from SAR ADC (for DMA), 0: I2S input data is from GPIO matrix"]
    #[inline(always)]
    pub fn data_to_i2s(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 25)
    }
    #[doc = "Bits 26:27 - force option to xpd sar1 blocks"]
    #[inline(always)]
    pub fn xpd_sar1_force(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 2, XPD_SAR1_FORCE> {
        <crate::FieldWriter<'_, CTRL_SPEC, 2, XPD_SAR1_FORCE>>::new(self, 26)
    }
    #[doc = "Bits 28:29 - force option to xpd sar2 blocks"]
    #[inline(always)]
    pub fn xpd_sar2_force(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 2, XPD_SAR1_FORCE> {
        <crate::FieldWriter<'_, CTRL_SPEC, 2, XPD_SAR1_FORCE>>::new(self, 28)
    }
    #[doc = "Bits 30:31 - wait arbit signal stable after sar_done"]
    #[inline(always)]
    pub fn wait_arb_cycle(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, CTRL_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`CTRL` register"]
pub struct CTRL_SPEC;
unsafe impl crate::RegisterSpec for CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x403f_c120;
}
