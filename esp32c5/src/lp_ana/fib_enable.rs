#[doc = "Register `FIB_ENABLE` reader"]
pub type R = crate::R<FIB_ENABLE_SPEC>;
#[doc = "Register `FIB_ENABLE` writer"]
pub type W = crate::W<FIB_ENABLE_SPEC>;
#[doc = "Field `BOD_RST` reader - Clear this bit to control the brownout mode1 reset with BOD_MODE1_CNTL. While it is set, the reset keeps its analog default."]
pub type BOD_RST_R = crate::BitReader;
#[doc = "Field `BOD_RST` writer - Clear this bit to control the brownout mode1 reset with BOD_MODE1_CNTL. While it is set, the reset keeps its analog default."]
pub type BOD_RST_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PWR_GLITCH_ENA` reader - Clear a bit to control its voltage glitch detector with the power glitch reset enable. While a bit is set, the hardware keeps the detector enabled."]
pub type PWR_GLITCH_ENA_R = crate::FieldReader;
#[doc = "Field `PWR_GLITCH_ENA` writer - Clear a bit to control its voltage glitch detector with the power glitch reset enable. While a bit is set, the hardware keeps the detector enabled."]
pub type PWR_GLITCH_ENA_W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bit 1 - Clear this bit to control the brownout mode1 reset with BOD_MODE1_CNTL. While it is set, the reset keeps its analog default."]
    #[inline(always)]
    pub fn bod_rst(&self) -> BOD_RST_R {
        BOD_RST_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:5 - Clear a bit to control its voltage glitch detector with the power glitch reset enable. While a bit is set, the hardware keeps the detector enabled."]
    #[inline(always)]
    pub fn pwr_glitch_ena(&self) -> PWR_GLITCH_ENA_R {
        PWR_GLITCH_ENA_R::new(((self.bits >> 2) & 0x0f) as u8)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FIB_ENABLE")
            .field("bod_rst", &self.bod_rst())
            .field("pwr_glitch_ena", &self.pwr_glitch_ena())
            .finish()
    }
}
impl W {
    #[doc = "Bit 1 - Clear this bit to control the brownout mode1 reset with BOD_MODE1_CNTL. While it is set, the reset keeps its analog default."]
    #[inline(always)]
    pub fn bod_rst(&mut self) -> BOD_RST_W<'_, FIB_ENABLE_SPEC> {
        BOD_RST_W::new(self, 1)
    }
    #[doc = "Bits 2:5 - Clear a bit to control its voltage glitch detector with the power glitch reset enable. While a bit is set, the hardware keeps the detector enabled."]
    #[inline(always)]
    pub fn pwr_glitch_ena(&mut self) -> PWR_GLITCH_ENA_W<'_, FIB_ENABLE_SPEC> {
        PWR_GLITCH_ENA_W::new(self, 2)
    }
}
#[doc = "configure FIB REG\n\nYou can [`read`](crate::Reg::read) this register and get [`fib_enable::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fib_enable::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FIB_ENABLE_SPEC;
impl crate::RegisterSpec for FIB_ENABLE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fib_enable::R`](R) reader structure"]
impl crate::Readable for FIB_ENABLE_SPEC {}
#[doc = "`write(|w| ..)` method takes [`fib_enable::W`](W) writer structure"]
impl crate::Writable for FIB_ENABLE_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FIB_ENABLE to value 0xffff_ffff"]
impl crate::Resettable for FIB_ENABLE_SPEC {
    const RESET_VALUE: u32 = 0xffff_ffff;
}
