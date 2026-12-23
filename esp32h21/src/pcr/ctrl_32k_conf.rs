#[doc = "Register `CTRL_32K_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL_32K_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "This field indicates which one 32KHz clock will be used by timergroup. 1: XTAL32K (default), 2/3: 32KHz from pad GPIO0.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CLK32K_SEL {
    #[doc = "1: XTAL32K_CLK."]
    Xtal32k = 1,
    #[doc = "2: OSC_SLOW_CLK (value 3 also selects OSC_SLOW_CLK)."]
    OscSlow = 2,
}
impl From<CLK32K_SEL> for u8 {
    #[inline(always)]
    fn from(variant: CLK32K_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CLK32K_SEL {
    type Ux = u8;
}
impl crate::IsEnum for CLK32K_SEL {}
impl crate::FieldReader<CLK32K_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<CLK32K_SEL> {
        match self.bits {
            1 => Some(CLK32K_SEL::Xtal32k),
            2 => Some(CLK32K_SEL::OscSlow),
            _ => None,
        }
    }
    #[doc = "XTAL32K_CLK."]
    #[inline(always)]
    pub fn is_xtal32k(&self) -> bool {
        *self == CLK32K_SEL::Xtal32k
    }
    #[doc = "OSC_SLOW_CLK (value 3 also selects OSC_SLOW_CLK)."]
    #[inline(always)]
    pub fn is_osc_slow(&self) -> bool {
        *self == CLK32K_SEL::OscSlow
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CLK32K_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL32K_CLK."]
    #[inline(always)]
    pub fn xtal32k(self) -> &'a mut REG::W {
        self.variant(CLK32K_SEL::Xtal32k)
    }
    #[doc = "OSC_SLOW_CLK (value 3 also selects OSC_SLOW_CLK)."]
    #[inline(always)]
    pub fn osc_slow(self) -> &'a mut REG::W {
        self.variant(CLK32K_SEL::OscSlow)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - This field indicates which one 32KHz clock will be used by timergroup. 1: XTAL32K (default), 2/3: 32KHz from pad GPIO0."]
    #[inline(always)]
    pub fn _32k_sel(&self) -> crate::FieldReader<CLK32K_SEL> {
        <crate::FieldReader<CLK32K_SEL>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - This field indicates which one 32KHz clock will be used by MODEM_SYSTEM. 1: XTAL32K(default), 2/3: 32KHz from pad GPIO0."]
    #[inline(always)]
    pub fn _32k_modem_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - This field indicates which one 32KHz clock will be used by timergroup. 1: XTAL32K (default), 2/3: 32KHz from pad GPIO0."]
    #[inline(always)]
    pub fn _32k_sel(&mut self) -> crate::FieldWriter<'_, CTRL_32K_CONF_SPEC, 2, CLK32K_SEL> {
        <crate::FieldWriter<'_, CTRL_32K_CONF_SPEC, 2, CLK32K_SEL>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - This field indicates which one 32KHz clock will be used by MODEM_SYSTEM. 1: XTAL32K(default), 2/3: 32KHz from pad GPIO0."]
    #[inline(always)]
    pub fn _32k_modem_sel(&mut self) -> crate::FieldWriter<'_, CTRL_32K_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, CTRL_32K_CONF_SPEC, 2>>::new(self, 2)
    }
}
#[doc = "`CTRL_32K_CONF` register"]
pub struct CTRL_32K_CONF_SPEC;
unsafe impl crate::RegisterSpec for CTRL_32K_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x05;
}
