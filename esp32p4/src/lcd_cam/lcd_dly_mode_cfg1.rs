#[doc = "Register `LCD_DLY_MODE_CFG1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LCD_DLY_MODE_CFG1` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "The output data bit %s is delayed by module clock LCD_CLK\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DELAY_MODE {
    #[doc = "0: Output without delay"]
    None        = 0,
    #[doc = "1: Delayed by the rising edge of LCD_CLK"]
    RaisingEdge = 1,
    #[doc = "2: Delayed by the falling edge of LCD_CLK"]
    FallingEdge = 2,
}
impl From<DELAY_MODE> for u8 {
    #[inline(always)]
    fn from(variant: DELAY_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for DELAY_MODE {
    type Ux = u8;
}
impl crate::IsEnum for DELAY_MODE {}
impl crate::FieldReader<DELAY_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<DELAY_MODE> {
        match self.bits {
            0 => Some(DELAY_MODE::None),
            1 => Some(DELAY_MODE::RaisingEdge),
            2 => Some(DELAY_MODE::FallingEdge),
            _ => None,
        }
    }
    #[doc = "Output without delay"]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == DELAY_MODE::None
    }
    #[doc = "Delayed by the rising edge of LCD_CLK"]
    #[inline(always)]
    pub fn is_raising_edge(&self) -> bool {
        *self == DELAY_MODE::RaisingEdge
    }
    #[doc = "Delayed by the falling edge of LCD_CLK"]
    #[inline(always)]
    pub fn is_falling_edge(&self) -> bool {
        *self == DELAY_MODE::FallingEdge
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, DELAY_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Output without delay"]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(DELAY_MODE::None)
    }
    #[doc = "Delayed by the rising edge of LCD_CLK"]
    #[inline(always)]
    pub fn raising_edge(self) -> &'a mut REG::W {
        self.variant(DELAY_MODE::RaisingEdge)
    }
    #[doc = "Delayed by the falling edge of LCD_CLK"]
    #[inline(always)]
    pub fn falling_edge(self) -> &'a mut REG::W {
        self.variant(DELAY_MODE::FallingEdge)
    }
}
#[doc = "The output LCD_CD is delayed by module clock LCD_CLK. 0: output without delayed. 1: delay by the positive edge of LCD_CLK. 2: delay by the negative edge of LCD_CLK.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CTRL_DELAY_MODE {
    #[doc = "0: No delay."]
    None        = 0,
    #[doc = "1: Delay on rising edge of LCD_CLK."]
    RisingEdge  = 1,
    #[doc = "2: Delay on falling edge of LCD_CLK."]
    FallingEdge = 2,
}
impl From<CTRL_DELAY_MODE> for u8 {
    #[inline(always)]
    fn from(variant: CTRL_DELAY_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CTRL_DELAY_MODE {
    type Ux = u8;
}
impl crate::IsEnum for CTRL_DELAY_MODE {}
impl crate::FieldReader<CTRL_DELAY_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<CTRL_DELAY_MODE> {
        match self.bits {
            0 => Some(CTRL_DELAY_MODE::None),
            1 => Some(CTRL_DELAY_MODE::RisingEdge),
            2 => Some(CTRL_DELAY_MODE::FallingEdge),
            _ => None,
        }
    }
    #[doc = "No delay."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == CTRL_DELAY_MODE::None
    }
    #[doc = "Delay on rising edge of LCD_CLK."]
    #[inline(always)]
    pub fn is_rising_edge(&self) -> bool {
        *self == CTRL_DELAY_MODE::RisingEdge
    }
    #[doc = "Delay on falling edge of LCD_CLK."]
    #[inline(always)]
    pub fn is_falling_edge(&self) -> bool {
        *self == CTRL_DELAY_MODE::FallingEdge
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CTRL_DELAY_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "No delay."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(CTRL_DELAY_MODE::None)
    }
    #[doc = "Delay on rising edge of LCD_CLK."]
    #[inline(always)]
    pub fn rising_edge(self) -> &'a mut REG::W {
        self.variant(CTRL_DELAY_MODE::RisingEdge)
    }
    #[doc = "Delay on falling edge of LCD_CLK."]
    #[inline(always)]
    pub fn falling_edge(self) -> &'a mut REG::W {
        self.variant(CTRL_DELAY_MODE::FallingEdge)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "The output data bit (16-23) is delayed by module clock LCD_CLK"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DOUT16_MODE` field.</div>"]
    #[inline(always)]
    pub fn dout_mode(&self, n: u8) -> crate::FieldReader<DELAY_MODE> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::FieldReader<DELAY_MODE>>::new(((self.bits >> (n * 2)) & 3) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The output data bit (16-23) is delayed by module clock LCD_CLK"]
    #[inline(always)]
    pub fn dout_mode_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader<DELAY_MODE>> {
        crate::FieldArrayIter::new(self.bits, 0, 2, 3, 8)
    }
    #[doc = "Bits 16:17 - The output LCD_CD is delayed by module clock LCD_CLK. 0: output without delayed. 1: delay by the positive edge of LCD_CLK. 2: delay by the negative edge of LCD_CLK."]
    #[inline(always)]
    pub fn lcd_cd_mode(&self) -> crate::FieldReader<CTRL_DELAY_MODE> {
        <crate::FieldReader<CTRL_DELAY_MODE>>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - The output LCD_DE is delayed by module clock LCD_CLK. 0: output without delayed. 1: delay by the positive edge of LCD_CLK. 2: delay by the negative edge of LCD_CLK."]
    #[inline(always)]
    pub fn lcd_de_mode(&self) -> crate::FieldReader<CTRL_DELAY_MODE> {
        <crate::FieldReader<CTRL_DELAY_MODE>>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - The output LCD_HSYNC is delayed by module clock LCD_CLK. 0: output without delayed. 1: delay by the positive edge of LCD_CLK. 2: delay by the negative edge of LCD_CLK."]
    #[inline(always)]
    pub fn lcd_hsync_mode(&self) -> crate::FieldReader<CTRL_DELAY_MODE> {
        <crate::FieldReader<CTRL_DELAY_MODE>>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:23 - The output LCD_VSYNC is delayed by module clock LCD_CLK. 0: output without delayed. 1: delay by the positive edge of LCD_CLK. 2: delay by the negative edge of LCD_CLK."]
    #[inline(always)]
    pub fn lcd_vsync_mode(&self) -> crate::FieldReader<CTRL_DELAY_MODE> {
        <crate::FieldReader<CTRL_DELAY_MODE>>::new(((self.bits >> 22) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "The output data bit (16-23) is delayed by module clock LCD_CLK"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DOUT16_MODE` field.</div>"]
    #[inline(always)]
    pub fn dout_mode(
        &mut self,
        n: u8,
    ) -> crate::FieldWriter<'_, LCD_DLY_MODE_CFG1_SPEC, 2, DELAY_MODE> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::FieldWriter<'_, LCD_DLY_MODE_CFG1_SPEC, 2, DELAY_MODE>>::new(self, n * 2)
    }
    #[doc = "Bits 16:17 - The output LCD_CD is delayed by module clock LCD_CLK. 0: output without delayed. 1: delay by the positive edge of LCD_CLK. 2: delay by the negative edge of LCD_CLK."]
    #[inline(always)]
    pub fn lcd_cd_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, LCD_DLY_MODE_CFG1_SPEC, 2, CTRL_DELAY_MODE> {
        <crate::FieldWriter<'_, LCD_DLY_MODE_CFG1_SPEC, 2, CTRL_DELAY_MODE>>::new(self, 16)
    }
    #[doc = "Bits 18:19 - The output LCD_DE is delayed by module clock LCD_CLK. 0: output without delayed. 1: delay by the positive edge of LCD_CLK. 2: delay by the negative edge of LCD_CLK."]
    #[inline(always)]
    pub fn lcd_de_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, LCD_DLY_MODE_CFG1_SPEC, 2, CTRL_DELAY_MODE> {
        <crate::FieldWriter<'_, LCD_DLY_MODE_CFG1_SPEC, 2, CTRL_DELAY_MODE>>::new(self, 18)
    }
    #[doc = "Bits 20:21 - The output LCD_HSYNC is delayed by module clock LCD_CLK. 0: output without delayed. 1: delay by the positive edge of LCD_CLK. 2: delay by the negative edge of LCD_CLK."]
    #[inline(always)]
    pub fn lcd_hsync_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, LCD_DLY_MODE_CFG1_SPEC, 2, CTRL_DELAY_MODE> {
        <crate::FieldWriter<'_, LCD_DLY_MODE_CFG1_SPEC, 2, CTRL_DELAY_MODE>>::new(self, 20)
    }
    #[doc = "Bits 22:23 - The output LCD_VSYNC is delayed by module clock LCD_CLK. 0: output without delayed. 1: delay by the positive edge of LCD_CLK. 2: delay by the negative edge of LCD_CLK."]
    #[inline(always)]
    pub fn lcd_vsync_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, LCD_DLY_MODE_CFG1_SPEC, 2, CTRL_DELAY_MODE> {
        <crate::FieldWriter<'_, LCD_DLY_MODE_CFG1_SPEC, 2, CTRL_DELAY_MODE>>::new(self, 22)
    }
}
#[doc = "`LCD_DLY_MODE_CFG1` register"]
pub struct LCD_DLY_MODE_CFG1_SPEC;
unsafe impl crate::RegisterSpec for LCD_DLY_MODE_CFG1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
