--Zerg Overlord
--scripted by Zedja

local SET_ZERG=0xe06
local CARD_HATCHERY=270000606
local TOKEN_LARVA=270000699

local s,id=GetID()

function s.initial_effect(c)
	c:EnableReviveLimit()
	c:SetSPSummonOnce(id)

	--Link Materials: 2 EARTH Insect monsters, including a "Zerg" monster, including a "Zerg" monster
	Link.AddProcedure(c,s.matfilter,2,2,s.lcheck)

	--If this face-up card would leave the field, return it to the Extra Deck instead
	local e1=Effect.CreateEffect(c)
	e1:SetType(EFFECT_TYPE_SINGLE)
	e1:SetProperty(EFFECT_FLAG_CANNOT_DISABLE)
	e1:SetCode(EFFECT_LEAVE_FIELD_REDIRECT)
	e1:SetCondition(function(e)
		local c=e:GetHandler()
		return c:IsFaceup() and c:GetDestination()~=LOCATION_EXTRA
	end)
	e1:SetValue(LOCATION_EXTRA)
	c:RegisterEffect(e1)

	--Your opponent cannot target "Zerg" Spells/Traps you control with card effects
	local e2=Effect.CreateEffect(c)
	e2:SetType(EFFECT_TYPE_FIELD)
	e2:SetProperty(EFFECT_FLAG_IGNORE_IMMUNE)
	e2:SetCode(EFFECT_CANNOT_BE_EFFECT_TARGET)
	e2:SetRange(LOCATION_MZONE)
	e2:SetTargetRange(LOCATION_ONFIELD,0)
	e2:SetTarget(function(e,c)
		return c:IsFaceup() and c:IsSetCard(SET_ZERG) and c:IsSpellTrap()
	end)
	e2:SetValue(aux.tgoval)
	c:RegisterEffect(e2)

	--Your opponent cannot target "Zerg" monsters this card points to with card effects
	local e3=e2:Clone()
	e3:SetTargetRange(LOCATION_MZONE,LOCATION_MZONE)
	e3:SetTarget(function(e,c)
		return c:IsFaceup() and c:IsSetCard(SET_ZERG)
			and e:GetHandler():GetLinkedGroup():IsContains(c)
	end)
	c:RegisterEffect(e3)

	--If this card is Link Summoned: Activate 1 "Zerg Hatchery"
	--or 1 "Zerg" Continuous Trap from your hand, Deck, or GY
	local e4=Effect.CreateEffect(c)
	e4:SetDescription(aux.Stringid(id,0))
	e4:SetType(EFFECT_TYPE_SINGLE+EFFECT_TYPE_TRIGGER_O)
	e4:SetProperty(EFFECT_FLAG_DELAY)
	e4:SetCode(EVENT_SPSUMMON_SUCCESS)
	e4:SetCountLimit(1,{id,0})
	e4:SetCondition(function(e)
		return e:GetHandler():IsLinkSummoned()
	end)
	e4:SetTarget(s.acttg)
	e4:SetOperation(s.actop)
	c:RegisterEffect(e4)

	--(Quick Effect): You can return 1 "Zerg" Fusion Monster
	--you control to the Extra Deck
	local e5=Effect.CreateEffect(c)
	e5:SetCategory(CATEGORY_TOEXTRA)
	e5:SetType(EFFECT_TYPE_QUICK_O)
	e5:SetCode(EVENT_FREE_CHAIN)
	e5:SetRange(LOCATION_MZONE)
	e5:SetCountLimit(1,{id,1})
	e5:SetTarget(s.fusquicktg)
	e5:SetOperation(s.fusquick)
	c:RegisterEffect(e5)

	--If a "Larva Token" is Special Summoned to your field (Quick Effect):
	--You can Fusion Summon 1 "Zerg" Fusion Monster from your Extra Deck
	--to a zone this card points to, using monsters you control as Fusion Material
	local e6=Effect.CreateEffect(c)
	e6:SetCategory(CATEGORY_SPECIAL_SUMMON+CATEGORY_FUSION_SUMMON)
	e6:SetType(EFFECT_TYPE_QUICK_O)
	e6:SetCode(EVENT_SPSUMMON_SUCCESS)
	e6:SetRange(LOCATION_MZONE)
	e6:SetCountLimit(1,{id,2})
	e6:SetCondition(s.tkcon)
	e6:SetTarget(s.fustg)
	e6:SetOperation(s.fusop)
	c:RegisterEffect(e6)
end

s.listed_names={id,CARD_HATCHERY}
s.listed_series={SET_ZERG}
s.material_setcode=SET_ZERG

--Link Materials
function s.matfilter(c,lc,sumtype,tp)
	return c:IsAttribute(ATTRIBUTE_EARTH,lc,sumtype,tp)
		and c:IsRace(RACE_INSECT,lc,sumtype,tp)
end

function s.lcheck(g,lc,sumtype,tp)
	return g:IsExists(Card.IsSetCard,1,nil,SET_ZERG,lc,sumtype,tp)
end

--Return a "Zerg" Fusion Monster to the Extra Deck
function s.fusquickfilter(c)
	return c:IsFaceup() and c:IsSetCard(SET_ZERG)
		and c:IsFusionMonster() and c:IsAbleToExtra()
end

function s.fusquicktg(e,tp,eg,ep,ev,re,r,rp,chk)
	if chk==0 then
		return Duel.IsExistingMatchingCard(
			s.fusquickfilter,tp,LOCATION_MZONE,0,1,nil
		)
	end
	Duel.SetOperationInfo(0,CATEGORY_TOEXTRA,nil,1,tp,LOCATION_MZONE)
end

function s.fusquick(e,tp,eg,ep,ev,re,r,rp)
	Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_TODECK)
	local g=Duel.SelectMatchingCard(
		tp,s.fusquickfilter,tp,LOCATION_MZONE,0,1,1,nil
	)
	if #g>0 then
		Duel.SendtoExtraP(g,nil,REASON_EFFECT)
	end
end

--Fusion Summon
-- Check both materials and the destination, including a zone freed by material.
function s.zonemat(mc,fc,mg,tp,zone)
	return Duel.GetLocationCountFromEx(tp,tp,mc,fc,zone)>0 and fc:CheckFusionMaterial(mg,mc,tp)
end
function s.fusfilter(fc,e,tp,mg,zone)
	if not (fc:IsSetCard(SET_ZERG) and fc:IsFusionMonster() and fc:IsCanBeSpecialSummoned(e,SUMMON_TYPE_FUSION,tp,false,false)) then return false end
	if Duel.GetLocationCountFromEx(tp,tp,nil,fc,zone)>0 then return fc:CheckFusionMaterial(mg,nil,tp) end
	return mg:IsExists(s.zonemat,1,nil,fc,mg,tp,zone)
end
function s.tkfilter(c,tp)
	return c:IsCode(TOKEN_LARVA) and c:IsControler(tp)
end
function s.tkcon(e,tp,eg,ep,ev,re,r,rp)
	return eg:IsExists(s.tkfilter,1,nil,tp)
end
function s.fusmat(c,e)
	return c:IsLocation(LOCATION_MZONE) and not c:IsImmuneToEffect(e)
end
function s.fustg(e,tp,eg,ep,ev,re,r,rp,chk)
	local zone=e:GetHandler():GetLinkedZone(tp)&ZONES_MMZ
	local mg=Duel.GetFusionMaterial(tp):Filter(s.fusmat,nil,e)
	if chk==0 then return zone~=0 and Duel.IsExistingMatchingCard(s.fusfilter,tp,LOCATION_EXTRA,0,1,nil,e,tp,mg,zone) end
	Duel.SetOperationInfo(0,CATEGORY_SPECIAL_SUMMON,nil,1,tp,LOCATION_EXTRA)
end
function s.fusop(e,tp,eg,ep,ev,re,r,rp)
	local c=e:GetHandler()
	if not c:IsRelateToEffect(e) or not c:IsFaceup() then return end
	local zone=c:GetLinkedZone(tp)&ZONES_MMZ
	if zone==0 then return end
	local mg=Duel.GetFusionMaterial(tp):Filter(s.fusmat,nil,e)
	local fg=Duel.GetMatchingGroup(s.fusfilter,tp,LOCATION_EXTRA,0,nil,e,tp,mg,zone)
	if #fg==0 then return end
	Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_SPSUMMON)
	local fc=fg:Select(tp,1,1,nil):GetFirst()
	local must=Group.CreateGroup()
	if Duel.GetLocationCountFromEx(tp,tp,nil,fc,zone)<=0 then
		Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_FMATERIAL)
		must=mg:FilterSelect(tp,s.zonemat,1,1,nil,fc,mg,tp,zone)
	end
	local mat=Duel.SelectFusionMaterial(tp,fc,mg,must,tp)
	fc:SetMaterial(mat)
	Duel.SendtoGrave(mat,REASON_EFFECT|REASON_MATERIAL|REASON_FUSION)
	Duel.BreakEffect()
	if Duel.SpecialSummon(fc,SUMMON_TYPE_FUSION,tp,tp,false,false,POS_FACEUP,zone)>0 then fc:CompleteProcedure() end
end
function s.actfilter(c,tp)
	if c:IsForbidden() then return false end
	if c:IsCode(CARD_HATCHERY) then return true end
	return Duel.GetLocationCount(tp,LOCATION_SZONE)>0
		and c:IsSetCard(SET_ZERG)
		and c:IsContinuousTrap()
		and c:CheckUniqueOnField(tp)
end

function s.acttg(e,tp,eg,ep,ev,re,r,rp,chk)
    if chk==0 then
        return Duel.IsExistingMatchingCard(
            s.actfilter,tp,
            LOCATION_HAND+LOCATION_DECK+LOCATION_GRAVE,
            0,1,nil,tp
        )
    end
    Duel.SetPossibleOperationInfo(
        0,CATEGORY_LEAVE_GRAVE,nil,1,tp,0
    )
end

function s.actop(e,tp,eg,ep,ev,re,r,rp)
	Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_TOFIELD)
	local sc=Duel.SelectMatchingCard(
		tp,s.actfilter,tp,
		LOCATION_HAND+LOCATION_DECK+LOCATION_GRAVE,
		0,1,1,nil,tp
	):GetFirst()

	if not sc then return end

	if sc:IsFieldSpell() then
		local fc=Duel.GetFieldCard(tp,LOCATION_FZONE,0)
		if fc then
			Duel.SendtoGrave(fc,REASON_RULE)
			Duel.BreakEffect()
		end
		Duel.MoveToField(sc,tp,tp,LOCATION_FZONE,POS_FACEUP,true)
	else
		Duel.MoveToField(sc,tp,tp,LOCATION_SZONE,POS_FACEUP,true)
	end
end