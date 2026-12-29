#[doc = "Register `CLK_EDGE_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK_EDGE_SEL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "It's used to select the clock phase of the output signal from phase 0, phase 90, phase 180, phase 270.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CLOCK_PHASE {
    #[doc = "0: 0 degree phase shift."]
    Deg0   = 0,
    #[doc = "1: 90 degree phase shift."]
    Deg90  = 1,
    #[doc = "4: 180 degree phase shift."]
    Deg180 = 4,
    #[doc = "6: 270 degree phase shift."]
    Deg270 = 6,
}
impl From<CLOCK_PHASE> for u8 {
    #[inline(always)]
    fn from(variant: CLOCK_PHASE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CLOCK_PHASE {
    type Ux = u8;
}
impl crate::IsEnum for CLOCK_PHASE {}
impl crate::FieldReader<CLOCK_PHASE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<CLOCK_PHASE> {
        match self.bits {
            0 => Some(CLOCK_PHASE::Deg0),
            1 => Some(CLOCK_PHASE::Deg90),
            4 => Some(CLOCK_PHASE::Deg180),
            6 => Some(CLOCK_PHASE::Deg270),
            _ => None,
        }
    }
    #[doc = "0 degree phase shift."]
    #[inline(always)]
    pub fn is_deg0(&self) -> bool {
        *self == CLOCK_PHASE::Deg0
    }
    #[doc = "90 degree phase shift."]
    #[inline(always)]
    pub fn is_deg90(&self) -> bool {
        *self == CLOCK_PHASE::Deg90
    }
    #[doc = "180 degree phase shift."]
    #[inline(always)]
    pub fn is_deg180(&self) -> bool {
        *self == CLOCK_PHASE::Deg180
    }
    #[doc = "270 degree phase shift."]
    #[inline(always)]
    pub fn is_deg270(&self) -> bool {
        *self == CLOCK_PHASE::Deg270
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, CLOCK_PHASE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "0 degree phase shift."]
    #[inline(always)]
    pub fn deg0(self) -> &'a mut REG::W {
        self.variant(CLOCK_PHASE::Deg0)
    }
    #[doc = "90 degree phase shift."]
    #[inline(always)]
    pub fn deg90(self) -> &'a mut REG::W {
        self.variant(CLOCK_PHASE::Deg90)
    }
    #[doc = "180 degree phase shift."]
    #[inline(always)]
    pub fn deg180(self) -> &'a mut REG::W {
        self.variant(CLOCK_PHASE::Deg180)
    }
    #[doc = "270 degree phase shift."]
    #[inline(always)]
    pub fn deg270(self) -> &'a mut REG::W {
        self.variant(CLOCK_PHASE::Deg270)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - It's used to select the clock phase of the output signal from phase 0, phase 90, phase 180, phase 270."]
    #[inline(always)]
    pub fn cclkin_edge_drv_sel(&self) -> crate::FieldReader<CLOCK_PHASE> {
        <crate::FieldReader<CLOCK_PHASE>>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - It's used to select the clock phase of the input signal from phase 0, phase 90, phase 180, phase 270."]
    #[inline(always)]
    pub fn cclkin_edge_sam_sel(&self) -> crate::FieldReader<CLOCK_PHASE> {
        <crate::FieldReader<CLOCK_PHASE>>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:8 - It's used to select the clock phase of the internal signal from phase 0, phase 90, phase 180, phase 270."]
    #[inline(always)]
    pub fn cclkin_edge_slf_sel(&self) -> crate::FieldReader<CLOCK_PHASE> {
        <crate::FieldReader<CLOCK_PHASE>>::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 9:12 - The high level of the divider clock. The value should be smaller than CCLKIN_EDGE_L."]
    #[inline(always)]
    pub fn ccllkin_edge_h(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0x0f) as u8)
    }
    #[doc = "Bits 13:16 - The low level of the divider clock. The value should be larger than CCLKIN_EDGE_H."]
    #[inline(always)]
    pub fn ccllkin_edge_l(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0x0f) as u8)
    }
    #[doc = "Bits 17:20 - The clock division of cclk_in."]
    #[inline(always)]
    pub fn ccllkin_edge_n(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x0f) as u8)
    }
    #[doc = "Bit 21 - Enable esdio mode."]
    #[inline(always)]
    pub fn esdio_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Enable esd mode."]
    #[inline(always)]
    pub fn esd_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Sdio clock enable."]
    #[inline(always)]
    pub fn cclk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - It's used to select the clock phase of the output signal from phase 0, phase 90, phase 180, phase 270."]
    #[inline(always)]
    pub fn cclkin_edge_drv_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 3, CLOCK_PHASE> {
        <crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 3, CLOCK_PHASE>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - It's used to select the clock phase of the input signal from phase 0, phase 90, phase 180, phase 270."]
    #[inline(always)]
    pub fn cclkin_edge_sam_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 3, CLOCK_PHASE> {
        <crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 3, CLOCK_PHASE>>::new(self, 3)
    }
    #[doc = "Bits 6:8 - It's used to select the clock phase of the internal signal from phase 0, phase 90, phase 180, phase 270."]
    #[inline(always)]
    pub fn cclkin_edge_slf_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 3, CLOCK_PHASE> {
        <crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 3, CLOCK_PHASE>>::new(self, 6)
    }
    #[doc = "Bits 9:12 - The high level of the divider clock. The value should be smaller than CCLKIN_EDGE_L."]
    #[inline(always)]
    pub fn ccllkin_edge_h(&mut self) -> crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 4> {
        <crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 4>>::new(self, 9)
    }
    #[doc = "Bits 13:16 - The low level of the divider clock. The value should be larger than CCLKIN_EDGE_H."]
    #[inline(always)]
    pub fn ccllkin_edge_l(&mut self) -> crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 4> {
        <crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 4>>::new(self, 13)
    }
    #[doc = "Bits 17:20 - The clock division of cclk_in."]
    #[inline(always)]
    pub fn ccllkin_edge_n(&mut self) -> crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 4> {
        <crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 4>>::new(self, 17)
    }
    #[doc = "Bit 21 - Enable esdio mode."]
    #[inline(always)]
    pub fn esdio_mode(&mut self) -> crate::BitWriter<'_, CLK_EDGE_SEL_SPEC> {
        <crate::BitWriter<'_, CLK_EDGE_SEL_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Enable esd mode."]
    #[inline(always)]
    pub fn esd_mode(&mut self) -> crate::BitWriter<'_, CLK_EDGE_SEL_SPEC> {
        <crate::BitWriter<'_, CLK_EDGE_SEL_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Sdio clock enable."]
    #[inline(always)]
    pub fn cclk_en(&mut self) -> crate::BitWriter<'_, CLK_EDGE_SEL_SPEC> {
        <crate::BitWriter<'_, CLK_EDGE_SEL_SPEC>>::new(self, 23)
    }
}
#[doc = "`CLK_EDGE_SEL` register"]
pub struct CLK_EDGE_SEL_SPEC;
unsafe impl crate::RegisterSpec for CLK_EDGE_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0082_0200;
}
