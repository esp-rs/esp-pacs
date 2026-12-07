#[doc = "Register `LCD_DATA_DOUT_MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LCD_DATA_DOUT_MODE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "The output data bit %s is delayed by module clock LCD_CLK. 0: output without delay. 1: delayed by the rising edge of LCD_CLK. 2: delayed by the falling edge of LCD_CLK.\n\nValue on reset: 0"]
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
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "The output data bit (0-15) is delayed by module clock LCD_CLK. 0: output without delay. 1: delayed by the rising edge of LCD_CLK. 2: delayed by the falling edge of LCD_CLK."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DOUT0_MODE` field.</div>"]
    #[inline(always)]
    pub fn dout_mode(&self, n: u8) -> crate::FieldReader<DELAY_MODE> {
        #[allow(clippy::no_effect)]
        [(); 16][n as usize];
        <crate::FieldReader<DELAY_MODE>>::new(((self.bits >> (n * 2)) & 3) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The output data bit (0-15) is delayed by module clock LCD_CLK. 0: output without delay. 1: delayed by the rising edge of LCD_CLK. 2: delayed by the falling edge of LCD_CLK."]
    #[inline(always)]
    pub fn dout_mode_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader<DELAY_MODE>> {
        crate::FieldArrayIter::new(self.bits, 0, 2, 3, 16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "The output data bit (0-15) is delayed by module clock LCD_CLK. 0: output without delay. 1: delayed by the rising edge of LCD_CLK. 2: delayed by the falling edge of LCD_CLK."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DOUT0_MODE` field.</div>"]
    #[inline(always)]
    pub fn dout_mode(
        &mut self,
        n: u8,
    ) -> crate::FieldWriter<'_, LCD_DATA_DOUT_MODE_SPEC, 2, DELAY_MODE> {
        #[allow(clippy::no_effect)]
        [(); 16][n as usize];
        <crate::FieldWriter<'_, LCD_DATA_DOUT_MODE_SPEC, 2, DELAY_MODE>>::new(self, n * 2)
    }
}
#[doc = "`LCD_DATA_DOUT_MODE` register"]
pub struct LCD_DATA_DOUT_MODE_SPEC;
unsafe impl crate::RegisterSpec for LCD_DATA_DOUT_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
