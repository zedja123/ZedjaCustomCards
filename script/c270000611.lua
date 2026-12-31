--Zerg Nydus Network
--scripted by Zedja
local SET_ZERG=0xe06
local s,id=GetID()

function s.initial_effect(c)
	--Activate 1 of these effects
	local e1=Effect.CreateEffect(c)
	e1:SetDescription(aux.Stringid(id,0))
	e1:SetType(EFFECT_TYPE_ACTIVATE)
	e1:SetCode(EVENT_FREE_CHAIN)
	e1:SetCountLimit(1,id)
	e1:SetHintTiming(0,TIMING_MAIN_END|TIMINGS_CHECK_MONSTER)
	e1:SetCondition(function() return Duel.IsMainPhase() end)
	e1:SetTarget(s.target)
	e1:SetOperation(s.operation)
	c:RegisterEffect(e1)

	--Set this card from your GY, but banish it when it leaves the field
	local e2=Effect.CreateEffect(c)
	e2:SetDescription(aux.Stringid(id,1))
	e2:SetCategory(CATEGORY_LEAVE_GRAVE+CATEGORY_SET)
	e2:SetType(EFFECT_TYPE_IGNITION)
	e2:SetRange(LOCATION_GRAVE)
	e2:SetCountLimit(1,{id,1})
	e2:SetCondition(aux.exccon)
	e2:SetCost(s.setcost)
	e2:SetTarget(s.settg)
	e2:SetOperation(s.setop)
	c:RegisterEffect(e2)
end

s.listed_series={SET_ZERG}

--The Fusion Monster must list the code of a face-up "Zerg" Continuous Trap you control.
function s.structfilter(c,fc)
	return c:IsFaceup() and c:IsSetCard(SET_ZERG) and c:IsContinuousTrap() and fc:ListsCode(c:GetCode())
end

function s.fusfilter(c,tp)
	return Duel.IsExistingMatchingCard(s.structfilter,tp,LOCATION_ONFIELD,0,1,nil,c)
end

--Only use Fusion Materials that are on the field and currently controlled by the player activating this effect.
function s.fusmat(c,e,tp)
	return c:IsLocation(LOCATION_MZONE) and c:IsControler(tp) and c:IsAbleToGrave()
end

function s.fusionparams(c)
	return {handler=c,fusfilter=s.fusfilter,matfilter=s.fusmat}
end

--The must_use argument is nil; mg is the allowed material group.
function s.linkfilter(c,mg)
	return c:IsSetCard(SET_ZERG) and c:IsLinkSummonable(nil,mg)
end

function s.linkmat(tp)
	return Duel.GetMatchingGroup(Card.IsFaceup,tp,LOCATION_MZONE,0,nil)
end

function s.linkgroup(tp,mg)
	return Duel.GetMatchingGroup(s.linkfilter,tp,LOCATION_EXTRA,0,nil,mg)
end

function s.target(e,tp,eg,ep,ev,re,r,rp,chk)
	local params=s.fusionparams(e:GetHandler())
	local b1=Fusion.SummonEffTG(params)(e,tp,eg,ep,ev,re,r,rp,0)

	local mg=s.linkmat(tp)
	local lg=s.linkgroup(tp,mg)
	local b2=(#lg>0)
	lg:DeleteGroup()
	mg:DeleteGroup()

	if chk==0 then return b1 or b2 end

	local op
	if b1 and b2 then
		--SelectOption returns 0 for the first option and 1 for the second.
		op=Duel.SelectOption(tp,true,aux.Stringid(id,2),aux.Stringid(id,3))+1
	elseif b1 then
		op=1
	else
		op=2
	end

	if op==1 then
		--Fusion Summon 1 eligible Fusion Monster using monsters you control as material.
		e:SetCategory(CATEGORY_SPECIAL_SUMMON+CATEGORY_FUSION_SUMMON)
		Fusion.SummonEffTG(params)(e,tp,eg,ep,ev,re,r,rp,1)
	else
		--Immediately after this effect resolves, Link Summon 1 "Zerg" Link Monster.
		e:SetCategory(CATEGORY_SPECIAL_SUMMON)
		Duel.SetOperationInfo(0,CATEGORY_SPECIAL_SUMMON,nil,1,tp,LOCATION_EXTRA)
	end
	--Set this after the Fusion helper's target function has run.
	e:SetLabel(op)
end

function s.operation(e,tp,eg,ep,ev,re,r,rp)
	if e:GetLabel()==1 then
		Fusion.SummonEffOP(s.fusionparams(e:GetHandler()))(e,tp,eg,ep,ev,re,r,rp)
	else
		--Rebuild the material pool at resolution in case the field changed in the chain.
		local mg=s.linkmat(tp)
		local lg=s.linkgroup(tp,mg)
		if #lg>0 then
			Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_SPSUMMON)
			local sc=lg:Select(tp,1,1,nil):GetFirst()
			if sc then
				--Duel.LinkSummon uses must_use first, then the allowed material group.
				Duel.LinkSummon(tp,sc,nil,mg)
			end
		end
		lg:DeleteGroup()
		mg:DeleteGroup()
	end
end

function s.costfilter(c)
	return c:IsFaceup() and c:IsSetCard(SET_ZERG) and (c:IsFusionMonster() or c:IsLinkMonster()) and c:IsAbleToExtraAsCost()
end

function s.setcost(e,tp,eg,ep,ev,re,r,rp,chk)
	if chk==0 then return Duel.IsExistingMatchingCard(s.costfilter,tp,LOCATION_MZONE,0,1,nil) end
	Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_TODECK)
	local g=Duel.SelectMatchingCard(tp,s.costfilter,tp,LOCATION_MZONE,0,1,1,nil)
	Duel.HintSelection(g)
	Duel.SendtoDeck(g,nil,SEQ_DECKSHUFFLE,REASON_COST)
end

function s.settg(e,tp,eg,ep,ev,re,r,rp,chk)
	local c=e:GetHandler()
	if chk==0 then return c:IsSSetable() end
	Duel.SetOperationInfo(0,CATEGORY_LEAVE_GRAVE,c,1,tp,0)
end

function s.setop(e,tp,eg,ep,ev,re,r,rp)
	local c=e:GetHandler()
	if c:IsRelateToEffect(e) and Duel.SSet(tp,c)>0 then
		--Banish it when it leaves the field
		local e1=Effect.CreateEffect(c)
		e1:SetDescription(3300)
		e1:SetType(EFFECT_TYPE_SINGLE)
		e1:SetProperty(EFFECT_FLAG_CANNOT_DISABLE+EFFECT_FLAG_CLIENT_HINT)
		e1:SetCode(EFFECT_LEAVE_FIELD_REDIRECT)
		e1:SetValue(LOCATION_REMOVED)
		e1:SetReset(RESET_EVENT|RESETS_REDIRECT)
		c:RegisterEffect(e1)
	end
end
