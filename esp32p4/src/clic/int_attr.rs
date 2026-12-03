#[doc = "Register `INT_ATTR%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u8,
}
#[doc = "Register `INT_ATTR%s` writer"]
#[repr(transparent)]
pub struct W {
    bits: u8,
}
#[doc = "Configures hardware vectoring for the ith CLIC machine mode interrupt.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SHV {
    #[doc = "0: Not hardware vectored. Upon taking this interrupt, the CPU will jump to the address configured in mtvec."]
    Software = 0,
    #[doc = "1: Hardware vectored. Upon taking this interrupt, the CPU will jump to the word address stored at (mtvt + 4*i) relative to the base address configured in mtvt."]
    Hardware = 1,
}
impl From<SHV> for bool {
    #[inline(always)]
    fn from(variant: SHV) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<SHV> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SHV {
        match self.bits {
            false => SHV::Software,
            true => SHV::Hardware,
        }
    }
    #[doc = "Not hardware vectored. Upon taking this interrupt, the CPU will jump to the address configured in mtvec."]
    #[inline(always)]
    pub fn is_software(&self) -> bool {
        *self == SHV::Software
    }
    #[doc = "Hardware vectored. Upon taking this interrupt, the CPU will jump to the word address stored at (mtvt + 4*i) relative to the base address configured in mtvt."]
    #[inline(always)]
    pub fn is_hardware(&self) -> bool {
        *self == SHV::Hardware
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, SHV>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Not hardware vectored. Upon taking this interrupt, the CPU will jump to the address configured in mtvec."]
    #[inline(always)]
    pub fn software(self) -> &'a mut REG::W {
        self.variant(SHV::Software)
    }
    #[doc = "Hardware vectored. Upon taking this interrupt, the CPU will jump to the word address stored at (mtvt + 4*i) relative to the base address configured in mtvt."]
    #[inline(always)]
    pub fn hardware(self) -> &'a mut REG::W {
        self.variant(SHV::Hardware)
    }
}
#[doc = "Configures the trigger type and polarity of the ith CLIC machine mode interrupt.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TRIG {
    #[doc = "0: interrupt is positive level-triggered"]
    PositiveLevel = 0,
    #[doc = "1: interrupt is positive edge-triggered"]
    PositiveEdge  = 1,
    #[doc = "2: interrupt is negative level-triggered"]
    NegativeLevel = 2,
    #[doc = "3: interrupt is negative edge-triggered"]
    NegativeEdge  = 3,
}
impl From<TRIG> for u8 {
    #[inline(always)]
    fn from(variant: TRIG) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TRIG {
    type Ux = u8;
}
impl crate::IsEnum for TRIG {}
impl crate::FieldReader<TRIG> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TRIG {
        match self.bits {
            0 => TRIG::PositiveLevel,
            1 => TRIG::PositiveEdge,
            2 => TRIG::NegativeLevel,
            3 => TRIG::NegativeEdge,
            _ => unreachable!(),
        }
    }
    #[doc = "interrupt is positive level-triggered"]
    #[inline(always)]
    pub fn is_positive_level(&self) -> bool {
        *self == TRIG::PositiveLevel
    }
    #[doc = "interrupt is positive edge-triggered"]
    #[inline(always)]
    pub fn is_positive_edge(&self) -> bool {
        *self == TRIG::PositiveEdge
    }
    #[doc = "interrupt is negative level-triggered"]
    #[inline(always)]
    pub fn is_negative_level(&self) -> bool {
        *self == TRIG::NegativeLevel
    }
    #[doc = "interrupt is negative edge-triggered"]
    #[inline(always)]
    pub fn is_negative_edge(&self) -> bool {
        *self == TRIG::NegativeEdge
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, TRIG, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "interrupt is positive level-triggered"]
    #[inline(always)]
    pub fn positive_level(self) -> &'a mut REG::W {
        self.variant(TRIG::PositiveLevel)
    }
    #[doc = "interrupt is positive edge-triggered"]
    #[inline(always)]
    pub fn positive_edge(self) -> &'a mut REG::W {
        self.variant(TRIG::PositiveEdge)
    }
    #[doc = "interrupt is negative level-triggered"]
    #[inline(always)]
    pub fn negative_level(self) -> &'a mut REG::W {
        self.variant(TRIG::NegativeLevel)
    }
    #[doc = "interrupt is negative edge-triggered"]
    #[inline(always)]
    pub fn negative_edge(self) -> &'a mut REG::W {
        self.variant(TRIG::NegativeEdge)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u8 {
        self.bits
    }
    #[doc = "Bit 0 - Configures hardware vectoring for the ith CLIC machine mode interrupt."]
    #[inline(always)]
    pub fn shv(&self) -> crate::BitReader<SHV> {
        <crate::BitReader<SHV>>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - Configures the trigger type and polarity of the ith CLIC machine mode interrupt."]
    #[inline(always)]
    pub fn trig(&self) -> crate::FieldReader<TRIG> {
        <crate::FieldReader<TRIG>>::new((self.bits >> 1) & 3)
    }
    #[doc = "Bits 6:7 - Configures the privilege mode of the ith CLIC interrupt. This is hardwired to 0x3 as user mode interrupts are not supported."]
    #[inline(always)]
    pub fn mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits >> 6) & 3)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u8) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures hardware vectoring for the ith CLIC machine mode interrupt."]
    #[inline(always)]
    pub fn shv(&mut self) -> crate::BitWriter<'_, INT_ATTR_SPEC, SHV> {
        <crate::BitWriter<'_, INT_ATTR_SPEC, SHV>>::new(self, 0)
    }
    #[doc = "Bits 1:2 - Configures the trigger type and polarity of the ith CLIC machine mode interrupt."]
    #[inline(always)]
    pub fn trig(&mut self) -> crate::FieldWriter<'_, INT_ATTR_SPEC, 2, TRIG, crate::Safe> {
        <crate::FieldWriter<'_, INT_ATTR_SPEC, 2, TRIG, crate::Safe>>::new(self, 1)
    }
}
#[doc = "`INT_ATTR%s` register"]
pub struct INT_ATTR_SPEC;
unsafe impl crate::RegisterSpec for INT_ATTR_SPEC {
    type Ux = u8;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
