#[doc = "Register `LCD_DLY_MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LCD_DLY_MODE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "The output LCD_CD is delayed by module clock LCD_CLK. 0: output without delay. 1: delayed by the rising edge of LCD_CLK. 2: delayed by the falling edge of LCD_CLK.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DELAY_MODE {
    #[doc = "0: Output without delay."]
    None        = 0,
    #[doc = "1: Delayed by the rising edge of LCD_CLK."]
    RisingEdge  = 1,
    #[doc = "2: Delayed by the falling edge of LCD_CLK."]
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
            1 => Some(DELAY_MODE::RisingEdge),
            2 => Some(DELAY_MODE::FallingEdge),
            _ => None,
        }
    }
    #[doc = "Output without delay."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == DELAY_MODE::None
    }
    #[doc = "Delayed by the rising edge of LCD_CLK."]
    #[inline(always)]
    pub fn is_rising_edge(&self) -> bool {
        *self == DELAY_MODE::RisingEdge
    }
    #[doc = "Delayed by the falling edge of LCD_CLK."]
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
    #[doc = "Output without delay."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(DELAY_MODE::None)
    }
    #[doc = "Delayed by the rising edge of LCD_CLK."]
    #[inline(always)]
    pub fn rising_edge(self) -> &'a mut REG::W {
        self.variant(DELAY_MODE::RisingEdge)
    }
    #[doc = "Delayed by the falling edge of LCD_CLK."]
    #[inline(always)]
    pub fn falling_edge(self) -> &'a mut REG::W {
        self.variant(DELAY_MODE::FallingEdge)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - The output LCD_CD is delayed by module clock LCD_CLK. 0: output without delay. 1: delayed by the rising edge of LCD_CLK. 2: delayed by the falling edge of LCD_CLK."]
    #[inline(always)]
    pub fn lcd_cd_mode(&self) -> crate::FieldReader<DELAY_MODE> {
        <crate::FieldReader<DELAY_MODE>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - The output LCD_DE is delayed by module clock LCD_CLK. 0: output without delay. 1: delayed by the rising edge of LCD_CLK. 2: delayed by the falling edge of LCD_CLK."]
    #[inline(always)]
    pub fn lcd_de_mode(&self) -> crate::FieldReader<DELAY_MODE> {
        <crate::FieldReader<DELAY_MODE>>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - The output LCD_HSYNC is delayed by module clock LCD_CLK. 0: output without delay. 1: delayed by the rising edge of LCD_CLK. 2: delayed by the falling edge of LCD_CLK."]
    #[inline(always)]
    pub fn lcd_hsync_mode(&self) -> crate::FieldReader<DELAY_MODE> {
        <crate::FieldReader<DELAY_MODE>>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - The output LCD_VSYNC is delayed by module clock LCD_CLK. 0: output without delay. 1: delayed by the rising edge of LCD_CLK. 2: delay by the falling edge of LCD_CLK."]
    #[inline(always)]
    pub fn lcd_vsync_mode(&self) -> crate::FieldReader<DELAY_MODE> {
        <crate::FieldReader<DELAY_MODE>>::new(((self.bits >> 6) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - The output LCD_CD is delayed by module clock LCD_CLK. 0: output without delay. 1: delayed by the rising edge of LCD_CLK. 2: delayed by the falling edge of LCD_CLK."]
    #[inline(always)]
    pub fn lcd_cd_mode(&mut self) -> crate::FieldWriter<'_, LCD_DLY_MODE_SPEC, 2, DELAY_MODE> {
        <crate::FieldWriter<'_, LCD_DLY_MODE_SPEC, 2, DELAY_MODE>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - The output LCD_DE is delayed by module clock LCD_CLK. 0: output without delay. 1: delayed by the rising edge of LCD_CLK. 2: delayed by the falling edge of LCD_CLK."]
    #[inline(always)]
    pub fn lcd_de_mode(&mut self) -> crate::FieldWriter<'_, LCD_DLY_MODE_SPEC, 2, DELAY_MODE> {
        <crate::FieldWriter<'_, LCD_DLY_MODE_SPEC, 2, DELAY_MODE>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - The output LCD_HSYNC is delayed by module clock LCD_CLK. 0: output without delay. 1: delayed by the rising edge of LCD_CLK. 2: delayed by the falling edge of LCD_CLK."]
    #[inline(always)]
    pub fn lcd_hsync_mode(&mut self) -> crate::FieldWriter<'_, LCD_DLY_MODE_SPEC, 2, DELAY_MODE> {
        <crate::FieldWriter<'_, LCD_DLY_MODE_SPEC, 2, DELAY_MODE>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - The output LCD_VSYNC is delayed by module clock LCD_CLK. 0: output without delay. 1: delayed by the rising edge of LCD_CLK. 2: delay by the falling edge of LCD_CLK."]
    #[inline(always)]
    pub fn lcd_vsync_mode(&mut self) -> crate::FieldWriter<'_, LCD_DLY_MODE_SPEC, 2, DELAY_MODE> {
        <crate::FieldWriter<'_, LCD_DLY_MODE_SPEC, 2, DELAY_MODE>>::new(self, 6)
    }
}
#[doc = "`LCD_DLY_MODE` register"]
pub struct LCD_DLY_MODE_SPEC;
unsafe impl crate::RegisterSpec for LCD_DLY_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
